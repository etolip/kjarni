using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;

namespace Kjarni
{
    /// <summary>Where captured audio comes from.</summary>
    public enum AudioSource
    {
        /// <summary>A microphone or other input.</summary>
        Microphone = 0,

        /// <summary>What the computer plays: WASAPI loopback on Windows, a process tap on
        /// macOS 14.2 or newer, the PulseAudio or PipeWire monitor on Linux.</summary>
        SystemAudio = 1,

        /// <summary>An audio file played back at its own pace, as a device would deliver
        /// it. The device is the file's path. Needs no audio hardware.</summary>
        File = 2,
    }

    /// <summary>A device that can be captured from.</summary>
    /// <param name="Name">The name to open it by.</param>
    /// <param name="Description">A longer description, empty when the system gives none.</param>
    /// <param name="IsDefault">Whether it is the system's default.</param>
    public sealed record AudioDevice(string Name, string Description, bool IsDefault);

    /// <summary>
    /// Records the microphone, what the computer plays, or a file, delivering mono samples
    /// in -1..1 at a chosen rate. It records until stopped or disposed, keeping up to ten
    /// minutes of what has not been read. Each capture is its own stream, so the
    /// microphone and system audio can be open at once and kept as separate tracks.
    /// </summary>
    /// <example>
    /// <code>
    /// using var mic = new Capture(sampleRate: 24000);
    /// using var live = transcriber.Live(24000);
    /// while (mic.Read(TimeSpan.FromMilliseconds(100)) is { } samples)
    ///     foreach (var word in live.Push(samples))
    ///         Console.Write(word.Text + " ");
    /// </code>
    /// </example>
    public sealed class Capture : IDisposable
    {
        private IntPtr _handle;
        private readonly float[] _buffer;

        /// <summary>The devices <paramref name="source"/> can capture from. On Linux,
        /// ALSA's devices for the microphone and the default output's monitor for system
        /// audio.</summary>
        public static IReadOnlyList<AudioDevice> Devices(AudioSource source = AudioSource.Microphone)
        {
            Native.CheckError(Native.kjarni_audio_devices((int)source, out var raw));
            try
            {
                var len = (int)raw.Len;
                var devices = new AudioDevice[len];
                var size = Marshal.SizeOf<Native.KjarniAudioDevice>();
                for (int i = 0; i < len; i++)
                {
                    var d = Marshal.PtrToStructure<Native.KjarniAudioDevice>(IntPtr.Add(raw.Devices, i * size));
                    devices[i] = new AudioDevice(Text(d.Name), Text(d.Description), d.IsDefault);
                }
                return devices;
            }
            finally
            {
                Native.kjarni_audio_devices_free(raw);
            }
        }

        /// <summary>Opens a source and starts recording.</summary>
        /// <param name="source">Where the audio comes from.</param>
        /// <param name="device">The device by name or part of it, or null for the default.
        /// For <see cref="AudioSource.File"/>, the file's path.</param>
        /// <param name="sampleRate">The rate samples are delivered at, resampled from the
        /// device's.</param>
        /// <param name="wavPath">Also write what is captured here, as 16-bit mono WAV.</param>
        /// <exception cref="KjarniException">With <see cref="KjarniErrorCode.DeviceLost"/>
        /// when the device cannot be found or opened.</exception>
        public Capture(
            AudioSource source = AudioSource.Microphone,
            string? device = null,
            int sampleRate = 16000,
            string? wavPath = null)
        {
            if (sampleRate <= 0)
                throw new ArgumentOutOfRangeException(nameof(sampleRate), "must be above zero");
            var config = Native.kjarni_capture_config_default();
            config.Source = (int)source;
            config.SampleRate = (uint)sampleRate;
            config.Device = Native.Utf8OrNull(device);
            config.WavPath = Native.Utf8OrNull(wavPath);
            try
            {
                Native.CheckError(Native.kjarni_capture_open(ref config, out _handle));
            }
            finally
            {
                Marshal.FreeCoTaskMem(config.Device);
                Marshal.FreeCoTaskMem(config.WavPath);
            }
            _buffer = new float[sampleRate];
        }

        /// <summary>The rate samples are delivered at.</summary>
        public int SampleRate
        {
            get
            {
                ThrowIfDisposed();
                return (int)Native.kjarni_capture_sample_rate(_handle);
            }
        }

        /// <summary>The name of the device being recorded, or the file's path.</summary>
        public string DeviceName
        {
            get
            {
                ThrowIfDisposed();
                return Text(Native.kjarni_capture_device_name(_handle));
            }
        }

        /// <summary>
        /// Everything captured since the last read, up to a second of it, waiting up to
        /// <paramref name="timeout"/> for something: empty when nothing came in time, and
        /// null once the capture has stopped or a file has played to its end and everything
        /// has been read.
        /// </summary>
        /// <exception cref="KjarniException">With <see cref="KjarniErrorCode.DeviceLost"/>
        /// once the device has failed or gone away; samples from before that are read
        /// first.</exception>
        public float[]? Read(TimeSpan timeout)
        {
            var n = Read(_buffer, timeout);
            return n < 0 ? null : _buffer.AsSpan(0, n).ToArray();
        }

        /// <summary>
        /// Reads into <paramref name="buffer"/>, waiting up to <paramref name="timeout"/>
        /// for something. Returns how many samples were written, 0 when nothing came in
        /// time, or -1 once the capture has stopped or a file has played to its end and
        /// everything has been read.
        /// </summary>
        public unsafe int Read(Span<float> buffer, TimeSpan timeout)
        {
            ThrowIfDisposed();
            if (buffer.IsEmpty)
                throw new ArgumentException("must hold at least one sample", nameof(buffer));
            var ms = (uint)Math.Clamp(timeout.TotalMilliseconds, 0, uint.MaxValue);
            KjarniErrorCode code;
            UIntPtr written;
            fixed (float* ptr = buffer)
            {
                code = Native.kjarni_capture_read(_handle, ptr, (UIntPtr)buffer.Length, ms, out written);
            }
            switch (code)
            {
                case KjarniErrorCode.Timeout:
                    return 0;
                case KjarniErrorCode.StreamEnded:
                    return -1;
                default:
                    Native.CheckError(code);
                    return (int)written;
            }
        }

        /// <summary>Stops recording and finishes the WAV file. Samples not yet read can
        /// still be read. Throws if writing the WAV file failed.</summary>
        public void Stop()
        {
            ThrowIfDisposed();
            Native.CheckError(Native.kjarni_capture_stop(_handle));
        }

        /// <summary>Stops recording and releases the capture.</summary>
        public void Dispose()
        {
            if (_handle != IntPtr.Zero)
            {
                Native.kjarni_capture_free(_handle);
                _handle = IntPtr.Zero;
            }
            GC.SuppressFinalize(this);
        }

        /// <summary>Releases the capture if <see cref="Dispose"/> was not called.</summary>
        ~Capture()
        {
            Dispose();
        }

        private static string Text(IntPtr ptr) =>
            ptr == IntPtr.Zero ? "" : Marshal.PtrToStringUTF8(ptr) ?? "";

        private void ThrowIfDisposed()
        {
            if (_handle == IntPtr.Zero)
                throw new ObjectDisposedException(nameof(Capture));
        }
    }
}
