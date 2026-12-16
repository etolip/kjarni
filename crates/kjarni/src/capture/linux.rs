//! Linux capture. Microphones through ALSA; system audio through the
//! PulseAudio monitor of an output, which PipeWire serves as well. Both
//! libraries are loaded when a capture opens.

use std::ffi::{CStr, CString, c_char, c_int, c_long, c_uint, c_ulong, c_void};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::thread::JoinHandle;

use anyhow::{Result, anyhow};
use libloading::Library;

use super::{Device, Event, Opened, Sink};

/// The monitor of the default output, in PulseAudio's naming.
const DEFAULT_MONITOR: &str = "@DEFAULT_MONITOR@";

pub(super) fn devices(system: bool) -> Result<Vec<Device>> {
    if system {
        // Listing monitors needs PulseAudio's full asynchronous API; the
        // default output's monitor covers what the computer plays.
        return Ok(vec![Device {
            name: DEFAULT_MONITOR.into(),
            description: "What the default output plays".into(),
            is_default: true,
        }]);
    }
    alsa_inputs()
}

pub(super) fn open(system: bool, device: Option<&str>, rate: u32, sink: Sink) -> Result<Opened> {
    if system {
        let device = device.unwrap_or(DEFAULT_MONITOR).to_string();
        spawn(device.clone(), rate, sink, move |rate| {
            Pulse::open(&device, rate)
        })
    } else {
        let device = device.unwrap_or("default").to_string();
        spawn(device.clone(), rate, sink, move |rate| {
            Pcm::open(&device, rate)
        })
    }
}

/// A device that delivers mono f32 samples at the rate it was opened with.
trait Reader {
    /// Fills `buffer`, returning how many samples came, or the error that
    /// stopped the device.
    fn read(&mut self, buffer: &mut [f32]) -> Result<usize, String>;
}

/// The capture thread; dropping it stops it.
struct Capture {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Capture {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Opens, reads and closes the device on one thread, handing each 20 ms piece
/// to `sink`.
fn spawn<R, F>(name: String, rate: u32, mut sink: Sink, open: F) -> Result<Opened>
where
    R: Reader,
    F: FnOnce(u32) -> Result<R> + Send + 'static,
{
    let stop = Arc::new(AtomicBool::new(false));
    let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel::<Result<()>>(1);
    let thread_stop = stop.clone();
    let thread = std::thread::Builder::new()
        .name("kjarni-capture-device".into())
        .spawn(move || {
            let mut reader = match open(rate) {
                Ok(reader) => reader,
                Err(e) => {
                    let _ = ready_tx.send(Err(e));
                    return;
                }
            };
            let _ = ready_tx.send(Ok(()));
            let mut buffer = vec![0f32; (rate as usize / 50).max(1)];
            while !thread_stop.load(Ordering::Relaxed) {
                match reader.read(&mut buffer) {
                    Ok(n) => {
                        if !sink(Event::Samples(buffer[..n].to_vec())) {
                            break;
                        }
                    }
                    Err(e) => {
                        sink(Event::Failed(e));
                        break;
                    }
                }
            }
        })?;
    match ready_rx.recv() {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            let _ = thread.join();
            return Err(e);
        }
        Err(_) => {
            let _ = thread.join();
            return Err(anyhow!("the capture thread stopped before opening"));
        }
    }
    Ok(Opened {
        stream: Box::new(Capture {
            stop,
            thread: Some(thread),
        }),
        rate,
        name,
    })
}

// ---------------------------------------------------------------- ALSA

const SND_PCM_STREAM_CAPTURE: c_int = 1;
const SND_PCM_FORMAT_FLOAT_LE: c_int = 14;
const SND_PCM_ACCESS_RW_INTERLEAVED: c_int = 3;
const LATENCY_US: c_uint = 100_000;

struct Alsa {
    open: unsafe extern "C" fn(*mut *mut c_void, *const c_char, c_int, c_int) -> c_int,
    set_params:
        unsafe extern "C" fn(*mut c_void, c_int, c_int, c_uint, c_uint, c_int, c_uint) -> c_int,
    readi: unsafe extern "C" fn(*mut c_void, *mut c_void, c_ulong) -> c_long,
    recover: unsafe extern "C" fn(*mut c_void, c_int, c_int) -> c_int,
    close: unsafe extern "C" fn(*mut c_void) -> c_int,
    strerror: unsafe extern "C" fn(c_int) -> *const c_char,
    name_hint: unsafe extern "C" fn(c_int, *const c_char, *mut *mut *mut c_void) -> c_int,
    get_hint: unsafe extern "C" fn(*const c_void, *const c_char) -> *mut c_char,
    free_hint: unsafe extern "C" fn(*mut *mut c_void) -> c_int,
    _lib: Library,
}

/// ALSA, loaded once and kept for the life of the process: it caches its
/// configuration in globals, which unloading the library would leak.
fn alsa() -> Result<&'static Alsa> {
    static ALSA: OnceLock<std::result::Result<Alsa, String>> = OnceLock::new();
    ALSA.get_or_init(|| Alsa::load().map_err(|e| e.to_string()))
        .as_ref()
        .map_err(|e| anyhow!("{e}"))
}

impl Alsa {
    fn load() -> Result<Self> {
        // SAFETY: libasound is a plain C library with no initialisers that
        // depend on the loading program.
        let lib = unsafe { Library::new("libasound.so.2") }.map_err(|e| {
            anyhow!(
                "could not load ALSA (libasound.so.2), which the microphone needs: {e}. \
                 Install it with your package manager, e.g. libasound2 or alsa-lib."
            )
        })?;
        // SAFETY: each symbol is ALSA's own, with the C signature given in
        // alsa/pcm.h, alsa/control.h and alsa/error.h.
        unsafe {
            Ok(Self {
                open: *lib.get(b"snd_pcm_open\0")?,
                set_params: *lib.get(b"snd_pcm_set_params\0")?,
                readi: *lib.get(b"snd_pcm_readi\0")?,
                recover: *lib.get(b"snd_pcm_recover\0")?,
                close: *lib.get(b"snd_pcm_close\0")?,
                strerror: *lib.get(b"snd_strerror\0")?,
                name_hint: *lib.get(b"snd_device_name_hint\0")?,
                get_hint: *lib.get(b"snd_device_name_get_hint\0")?,
                free_hint: *lib.get(b"snd_device_name_free_hint\0")?,
                _lib: lib,
            })
        }
    }

    fn error(&self, code: c_int) -> String {
        // SAFETY: snd_strerror returns a static string for any code.
        unsafe { CStr::from_ptr((self.strerror)(code)) }
            .to_string_lossy()
            .into_owned()
    }

    /// One field of a device hint, which ALSA allocates and the caller frees.
    fn hint(&self, hint: *const c_void, field: &CStr) -> Option<String> {
        // SAFETY: hint is an entry of the list from snd_device_name_hint.
        let value = unsafe { (self.get_hint)(hint, field.as_ptr()) };
        if value.is_null() {
            return None;
        }
        // SAFETY: value is a nul-terminated string ALSA allocated with malloc.
        let text = unsafe { CStr::from_ptr(value) }
            .to_string_lossy()
            .into_owned();
        // SAFETY: freed once, with the allocator that made it.
        unsafe { libc_free(value.cast()) };
        Some(text)
    }
}

unsafe extern "C" {
    #[link_name = "free"]
    fn libc_free(ptr: *mut c_void);
}

/// ALSA's PCM devices that can record.
fn alsa_inputs() -> Result<Vec<Device>> {
    let alsa = alsa()?;
    let mut out = std::mem::MaybeUninit::<*mut *mut c_void>::uninit();
    // SAFETY: card -1 asks for every card; out receives a NULL-terminated
    // list on success.
    let rc = unsafe { (alsa.name_hint)(-1, c"pcm".as_ptr(), out.as_mut_ptr()) };
    if rc < 0 {
        return Err(anyhow!("could not list ALSA devices: {}", alsa.error(rc)));
    }
    // SAFETY: snd_device_name_hint set out, as it returned success.
    let Some(hints) = std::ptr::NonNull::new(unsafe { out.assume_init() }) else {
        return Ok(Vec::new());
    };
    let mut devices = Vec::new();
    let mut at = hints.as_ptr();
    // SAFETY: the list ends with a NULL entry.
    while !unsafe { *at }.is_null() {
        let hint = unsafe { *at } as *const c_void;
        // IOID is absent for devices that both play and record.
        let records = alsa
            .hint(hint, c"IOID")
            .is_none_or(|direction| direction == "Input");
        if records && let Some(name) = alsa.hint(hint, c"NAME") {
            let description = alsa
                .hint(hint, c"DESC")
                .unwrap_or_default()
                .replace('\n', ", ");
            if name != "null" {
                devices.push(Device {
                    is_default: name == "default",
                    name,
                    description,
                });
            }
        }
        // SAFETY: still inside the NULL-terminated list.
        at = unsafe { at.add(1) };
    }
    // SAFETY: hints came from snd_device_name_hint and is freed once.
    unsafe { (alsa.free_hint)(hints.as_ptr()) };
    Ok(devices)
}

/// An ALSA PCM opened for mono f32 capture; ALSA converts the device's
/// format and rate.
struct Pcm {
    alsa: &'static Alsa,
    pcm: *mut c_void,
}

// SAFETY: the handle is used by one thread at a time, the one that owns it.
unsafe impl Send for Pcm {}

impl Pcm {
    fn open(name: &str, rate: u32) -> Result<Self> {
        let alsa = alsa()?;
        let c_name = CString::new(name)?;
        let mut pcm = std::ptr::null_mut();
        // SAFETY: pcm receives a handle on success; c_name is a valid C string.
        let rc = unsafe { (alsa.open)(&mut pcm, c_name.as_ptr(), SND_PCM_STREAM_CAPTURE, 0) };
        if rc < 0 {
            return Err(anyhow!(
                "could not open the microphone '{name}': {}",
                alsa.error(rc)
            ));
        }
        let pcm = Self { alsa, pcm };
        // SAFETY: pcm is open; soft_resample = 1 lets ALSA convert the rate.
        let rc = unsafe {
            (pcm.alsa.set_params)(
                pcm.pcm,
                SND_PCM_FORMAT_FLOAT_LE,
                SND_PCM_ACCESS_RW_INTERLEAVED,
                1,
                rate,
                1,
                LATENCY_US,
            )
        };
        if rc < 0 {
            return Err(anyhow!(
                "the microphone '{name}' cannot record {rate} Hz mono: {}. \
                 A 'plughw:' device converts for you.",
                pcm.alsa.error(rc)
            ));
        }
        Ok(pcm)
    }
}

impl Reader for Pcm {
    fn read(&mut self, buffer: &mut [f32]) -> Result<usize, String> {
        loop {
            // SAFETY: buffer holds buffer.len() mono f32 frames.
            let n = unsafe {
                (self.alsa.readi)(
                    self.pcm,
                    buffer.as_mut_ptr().cast(),
                    buffer.len() as c_ulong,
                )
            };
            if n >= 0 {
                return Ok(n as usize);
            }
            // An overrun or a suspend recovers; a device that went away does not.
            // SAFETY: pcm is open; n is the error ALSA returned.
            if unsafe { (self.alsa.recover)(self.pcm, n as c_int, 1) } < 0 {
                return Err(format!(
                    "the microphone stopped: {}",
                    self.alsa.error(n as c_int)
                ));
            }
        }
    }
}

impl Drop for Pcm {
    fn drop(&mut self) {
        // SAFETY: pcm is open and closed once.
        unsafe { (self.alsa.close)(self.pcm) };
    }
}

// ---------------------------------------------------------------- PulseAudio

const PA_STREAM_RECORD: c_int = 2;
const PA_SAMPLE_FLOAT32LE: c_int = 5;

#[repr(C)]
struct SampleSpec {
    format: c_int,
    rate: u32,
    channels: u8,
}

#[repr(C)]
struct BufferAttr {
    maxlength: u32,
    tlength: u32,
    prebuf: u32,
    minreq: u32,
    fragsize: u32,
}

type PaNew = unsafe extern "C" fn(
    *const c_char,
    *const c_char,
    c_int,
    *const c_char,
    *const c_char,
    *const SampleSpec,
    *const c_void,
    *const BufferAttr,
    *mut c_int,
) -> *mut c_void;

/// A PulseAudio record stream, mono f32; the server converts the rate.
struct Pulse {
    read: unsafe extern "C" fn(*mut c_void, *mut c_void, usize, *mut c_int) -> c_int,
    free: unsafe extern "C" fn(*mut c_void),
    strerror: unsafe extern "C" fn(c_int) -> *const c_char,
    stream: *mut c_void,
    _simple: Library,
    _pulse: Library,
}

// SAFETY: the stream is used by one thread at a time, the one that owns it.
unsafe impl Send for Pulse {}

impl Pulse {
    fn open(device: &str, rate: u32) -> Result<Self> {
        let load = |name: &str| {
            // SAFETY: PulseAudio's client libraries are plain C libraries.
            unsafe { Library::new(name) }.map_err(|e| {
                anyhow!(
                    "could not load {name}, which recording system audio needs: {e}. \
                     Install PulseAudio's client library (libpulse0 or libpulse), \
                     which PipeWire systems use too."
                )
            })
        };
        let pulse = load("libpulse.so.0")?;
        let simple = load("libpulse-simple.so.0")?;
        // SAFETY: the symbols have the C signatures in pulse/simple.h and
        // pulse/error.h.
        let (new, read, free, strerror) = unsafe {
            (
                *simple.get::<PaNew>(b"pa_simple_new\0")?,
                *simple.get(b"pa_simple_read\0")?,
                *simple.get(b"pa_simple_free\0")?,
                *pulse.get::<unsafe extern "C" fn(c_int) -> *const c_char>(b"pa_strerror\0")?,
            )
        };
        let spec = SampleSpec {
            format: PA_SAMPLE_FLOAT32LE,
            rate,
            channels: 1,
        };
        // 20 ms fragments keep the delay low; the rest is the server's choice.
        let attr = BufferAttr {
            maxlength: u32::MAX,
            tlength: u32::MAX,
            prebuf: u32::MAX,
            minreq: u32::MAX,
            fragsize: rate / 50 * 4,
        };
        let c_device = CString::new(device)?;
        let mut error = 0;
        // SAFETY: every pointer is valid for the call; a NULL channel map
        // takes the default for one channel.
        let stream = unsafe {
            new(
                std::ptr::null(),
                c"Kjarni".as_ptr(),
                PA_STREAM_RECORD,
                c_device.as_ptr(),
                c"System audio".as_ptr(),
                &spec,
                std::ptr::null(),
                &attr,
                &mut error,
            )
        };
        let message = |code: c_int| {
            // SAFETY: pa_strerror returns a static string for any code.
            unsafe { CStr::from_ptr(strerror(code)) }
                .to_string_lossy()
                .into_owned()
        };
        if stream.is_null() {
            return Err(anyhow!(
                "could not record system audio from '{device}': {}",
                message(error)
            ));
        }
        Ok(Self {
            read,
            free,
            strerror,
            stream,
            _simple: simple,
            _pulse: pulse,
        })
    }
}

impl Reader for Pulse {
    fn read(&mut self, buffer: &mut [f32]) -> Result<usize, String> {
        let mut error = 0;
        // SAFETY: buffer holds buffer.len() f32 samples; pa_simple_read fills
        // exactly that many bytes or fails.
        let rc = unsafe {
            (self.read)(
                self.stream,
                buffer.as_mut_ptr().cast(),
                std::mem::size_of_val(buffer),
                &mut error,
            )
        };
        if rc < 0 {
            // SAFETY: pa_strerror returns a static string for any code.
            let message = unsafe { CStr::from_ptr((self.strerror)(error)) }.to_string_lossy();
            return Err(format!("recording system audio stopped: {message}"));
        }
        Ok(buffer.len())
    }
}

impl Drop for Pulse {
    fn drop(&mut self) {
        // SAFETY: the stream is open and freed once.
        unsafe { (self.free)(self.stream) };
    }
}
