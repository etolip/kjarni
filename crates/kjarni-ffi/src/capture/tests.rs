use std::ffi::CStr;
use std::mem::{offset_of, size_of};

use super::*;

#[test]
fn the_structs_keep_their_c_layout() {
    assert_eq!(offset_of!(KjarniCaptureConfig, source), 0);
    assert_eq!(offset_of!(KjarniCaptureConfig, device), 8);
    assert_eq!(offset_of!(KjarniCaptureConfig, sample_rate), 16);
    assert_eq!(offset_of!(KjarniCaptureConfig, wav_path), 24);
    assert_eq!(size_of::<KjarniCaptureConfig>(), 32);
    assert_eq!(offset_of!(KjarniAudioDevice, name), 0);
    assert_eq!(offset_of!(KjarniAudioDevice, description), 8);
    assert_eq!(offset_of!(KjarniAudioDevice, is_default), 16);
    assert_eq!(size_of::<KjarniAudioDevice>(), 24);
    assert_eq!(KjarniAudioSource::File as i32, 2);
}

#[test]
fn the_default_config_is_the_default_microphone_at_16_khz() {
    let config = kjarni_capture_config_default();
    assert_eq!(config.source, KjarniAudioSource::Microphone);
    assert!(config.device.is_null() && config.wav_path.is_null());
    assert_eq!(config.sample_rate, 16_000);
}

/// Half a second of a 440 Hz tone at 48 kHz, as 16-bit WAV.
fn tone(dir: &std::path::Path) -> (CString, Vec<f32>) {
    let samples: Vec<f32> = (0..24_000)
        .map(|i| 0.25 * (2.0 * std::f32::consts::PI * 440.0 * i as f32 / 48_000.0).sin())
        .collect();
    let path = dir.join("tone.wav");
    std::fs::write(
        &path,
        kjarni_transformers::audio::wav_bytes(&samples, 48_000),
    )
    .unwrap();
    (CString::new(path.to_str().unwrap()).unwrap(), samples)
}

#[test]
fn a_file_is_read_through_the_c_api_until_it_ends() {
    let dir = tempfile::tempdir().unwrap();
    let (path, samples) = tone(dir.path());
    let wav = CString::new(dir.path().join("out.wav").to_str().unwrap()).unwrap();
    let mut config = kjarni_capture_config_default();
    config.source = KjarniAudioSource::File;
    config.device = path.as_ptr();
    config.sample_rate = 48_000;
    config.wav_path = wav.as_ptr();
    let mut capture = ptr::null_mut();
    unsafe {
        assert_eq!(
            kjarni_capture_open(&config, &mut capture),
            KjarniErrorCode::Ok
        );
        assert_eq!(kjarni_capture_sample_rate(capture), 48_000);
        assert_eq!(
            CStr::from_ptr(kjarni_capture_device_name(capture)),
            path.as_c_str()
        );
        let mut got = Vec::new();
        let mut buffer = [0f32; 500];
        let mut n = 0;
        let end = loop {
            match kjarni_capture_read(capture, buffer.as_mut_ptr(), buffer.len(), 5000, &mut n) {
                KjarniErrorCode::Ok => {
                    assert!(n > 0 && n <= 500);
                    got.extend_from_slice(&buffer[..n]);
                }
                other => break other,
            }
        };
        assert_eq!(end, KjarniErrorCode::StreamEnded);
        assert_eq!(n, 0);
        assert_eq!(got.len(), samples.len());
        let worst = got
            .iter()
            .zip(&samples)
            .map(|(a, b)| (a - b).abs())
            .fold(0f32, f32::max);
        assert!(worst <= 1.0 / 32768.0, "worst {worst}");
        assert_eq!(kjarni_capture_stop(capture), KjarniErrorCode::Ok);
        assert_eq!(kjarni_capture_stop(capture), KjarniErrorCode::Ok);
        kjarni_capture_free(capture);
    }
    let written = std::fs::metadata(dir.path().join("out.wav")).unwrap().len();
    assert_eq!(written, 44 + 2 * 24_000);
}

#[test]
fn a_stopped_capture_ends_and_nothing_comes_as_a_timeout() {
    let dir = tempfile::tempdir().unwrap();
    let (path, _) = tone(dir.path());
    let mut config = kjarni_capture_config_default();
    config.source = KjarniAudioSource::File;
    config.device = path.as_ptr();
    let mut capture = ptr::null_mut();
    unsafe {
        assert_eq!(
            kjarni_capture_open(&config, &mut capture),
            KjarniErrorCode::Ok
        );
        assert_eq!(kjarni_capture_sample_rate(capture), 16_000);
        let mut buffer = [0f32; 16_000];
        let mut n = 0;
        // The first 20 ms piece is not due yet.
        assert_eq!(
            kjarni_capture_read(capture, buffer.as_mut_ptr(), buffer.len(), 0, &mut n),
            KjarniErrorCode::Timeout
        );
        assert_eq!(kjarni_capture_stop(capture), KjarniErrorCode::Ok);
        let mut code = KjarniErrorCode::Ok;
        while code == KjarniErrorCode::Ok {
            code = kjarni_capture_read(capture, buffer.as_mut_ptr(), buffer.len(), 1000, &mut n);
        }
        assert_eq!(code, KjarniErrorCode::StreamEnded);
        kjarni_capture_free(capture);
    }
}

#[test]
fn bad_configs_are_refused_with_a_reason() {
    let missing = CString::new("/nonexistent/x.wav").unwrap();
    let nowhere = CString::new("/nonexistent/dir/out.wav").unwrap();
    let mut capture = ptr::null_mut();
    unsafe {
        let mut config = kjarni_capture_config_default();
        config.source = KjarniAudioSource::File;
        assert_eq!(
            kjarni_capture_open(&config, &mut capture),
            KjarniErrorCode::InvalidConfig
        );
        assert!(capture.is_null());
        config.device = missing.as_ptr();
        assert_eq!(
            kjarni_capture_open(&config, &mut capture),
            KjarniErrorCode::InvalidConfig
        );

        // A WAV file that cannot be created is the config's fault, not the device's.
        let mut config = kjarni_capture_config_default();
        config.wav_path = nowhere.as_ptr();
        assert_eq!(
            kjarni_capture_open(&config, &mut capture),
            KjarniErrorCode::InvalidConfig
        );
        let message = CStr::from_ptr(crate::error::kjarni_last_error_message());
        assert!(message.to_str().unwrap().contains("could not create"));

        assert_eq!(
            kjarni_capture_open(ptr::null(), &mut capture),
            KjarniErrorCode::NullPointer
        );
        let mut n = 0;
        assert_eq!(
            kjarni_capture_read(ptr::null(), [0f32; 1].as_mut_ptr(), 1, 0, &mut n),
            KjarniErrorCode::NullPointer
        );
        assert_eq!(kjarni_capture_sample_rate(ptr::null()), 0);
        assert!(kjarni_capture_device_name(ptr::null()).is_null());
        kjarni_capture_free(ptr::null_mut());
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_microphone_that_does_not_exist_is_a_lost_device() {
    let name = CString::new("no-such-microphone-anywhere").unwrap();
    let mut config = kjarni_capture_config_default();
    config.device = name.as_ptr();
    let mut capture = ptr::null_mut();
    unsafe {
        assert_eq!(
            kjarni_capture_open(&config, &mut capture),
            KjarniErrorCode::DeviceLost
        );
        assert!(capture.is_null());
    }
}

#[test]
fn a_file_source_lists_no_devices() {
    let mut devices = KjarniAudioDevices::empty();
    unsafe {
        assert_eq!(
            kjarni_audio_devices(KjarniAudioSource::File, &mut devices),
            KjarniErrorCode::Ok
        );
        assert_eq!(devices.len, 0);
        kjarni_audio_devices_free(devices);
        assert_eq!(
            kjarni_audio_devices(KjarniAudioSource::File, ptr::null_mut()),
            KjarniErrorCode::NullPointer
        );
    }
}

#[test]
fn device_lists_carry_their_strings() {
    let devices = KjarniAudioDevices::from_devices(vec![
        Device {
            name: "default".into(),
            description: "Default".into(),
            is_default: true,
        },
        Device {
            name: "hw:1,0".into(),
            description: String::new(),
            is_default: false,
        },
    ]);
    unsafe {
        let list = std::slice::from_raw_parts(devices.devices, devices.len);
        assert_eq!(CStr::from_ptr(list[0].name).to_str().unwrap(), "default");
        assert_eq!(
            CStr::from_ptr(list[0].description).to_str().unwrap(),
            "Default"
        );
        assert!(list[0].is_default && !list[1].is_default);
        assert_eq!(CStr::from_ptr(list[1].name).to_str().unwrap(), "hw:1,0");
        kjarni_audio_devices_free(devices);
    }
}
