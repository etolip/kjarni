using System;
using System.Collections.Generic;
using System.IO;
using System.Runtime.ExceptionServices;
using System.Runtime.InteropServices;

namespace Kjarni
{
    /// <summary>
    /// Mono audio from a <see cref="Speaker"/>.
    /// </summary>
    public sealed class Speech
    {
        /// <summary>Samples in -1..1.</summary>
        public float[] Samples { get; }

        /// <summary>Samples per second.</summary>
        public int SampleRate { get; }

        /// <summary>Wraps samples in -1..1 at <paramref name="sampleRate"/>.</summary>
        public Speech(float[] samples, int sampleRate)
        {
            Samples = samples ?? throw new ArgumentNullException(nameof(samples));
            SampleRate = sampleRate;
        }

        /// <summary>How long the audio lasts.</summary>
        public TimeSpan Duration =>
            SampleRate > 0 ? TimeSpan.FromSeconds((double)Samples.Length / SampleRate) : TimeSpan.Zero;

        /// <summary>The audio as a mono 16-bit PCM WAV file.</summary>
        public byte[] ToWav()
        {
            var handle = GCHandle.Alloc(Samples, GCHandleType.Pinned);
            try
            {
                var audio = new Native.KjarniAudio
                {
                    Samples = handle.AddrOfPinnedObject(),
                    Len = (UIntPtr)Samples.Length,
                    SampleRate = (uint)SampleRate,
                };
                var wav = new byte[44 + 2 * Samples.Length];
                Native.CheckError(Native.kjarni_audio_to_wav(ref audio, wav, (UIntPtr)wav.Length, out _));
                return wav;
            }
            finally
            {
                handle.Free();
            }
        }

        /// <summary>Writes the audio to <paramref name="path"/> as a mono 16-bit PCM WAV file.</summary>
        public void Save(string path) => File.WriteAllBytes(path, ToWav());

        internal static Speech Copy(IntPtr samples, UIntPtr len, uint sampleRate)
        {
            var output = new float[(int)len];
            if (samples != IntPtr.Zero && output.Length > 0)
                Marshal.Copy(samples, output, 0, output.Length);
            return new Speech(output, (int)sampleRate);
        }
    }

    /// <summary>
    /// Speaks English text with Kokoro-82M, at 24 kHz. <c>af_heart</c> and the other
    /// <c>a…</c> voices speak American English, and the <c>b…</c> voices British; voices in
    /// other languages speak phonemes.
    /// </summary>
    /// <example>
    /// <code>
    /// using var speaker = new Speaker();
    /// speaker.Speak("Hello from Kjarni.").Save("hello.wav");
    /// </code>
    /// </example>
    public class Speaker : IDisposable
    {
        private IntPtr _handle;
        private bool _disposed;

        /// <summary>
        /// Load Kokoro, downloading it on first use.
        /// </summary>
        /// <param name="model">Model name; the default is "kokoro-82m", the only text-to-speech model in the registry.</param>
        /// <param name="voice">The voice a call without one speaks in; "af_heart" when null. Several separated by commas are mixed.</param>
        /// <param name="speed">How fast a call without a speed speaks; above 1 is faster.</param>
        /// <param name="device">Compute device - "cpu" or "gpu"; on the GPU the decoder runs there.</param>
        /// <param name="cacheDir">Directory to cache downloaded models.</param>
        /// <param name="quiet">Suppress progress output.</param>
        /// <param name="modelPath">A local folder holding Kokoro, used instead of <paramref name="model"/> when given. Text needs the English dictionaries kjarni-ai/Kokoro-82M has; phonemes do not.</param>
        /// <param name="fallback">Read words the dictionaries lack, names mostly, with byt5-g2p (1.2 GB, downloaded with the model). Off, they are left out.</param>
        /// <param name="seed">The seed of the noise the voice is made from. The same seed, text and voice give the same audio.</param>
        public Speaker(
            string? model = null,
            string? voice = null,
            float speed = 1f,
            string device = "cpu",
            string? cacheDir = null,
            bool quiet = false,
            string? modelPath = null,
            bool fallback = true,
            ulong seed = 0)
        {
            var config = Native.kjarni_speaker_config_default();
            config.Device = device == "gpu" ? KjarniDevice.Gpu : KjarniDevice.Cpu;
            config.Quiet = quiet ? 1 : 0;
            config.Speed = speed;
            config.Fallback = fallback ? 1 : 0;
            config.Seed = seed;

            var modelPtr = Native.Utf8OrNull(model);
            var cacheDirPtr = Native.Utf8OrNull(cacheDir);
            var modelPathPtr = Native.Utf8OrNull(modelPath);
            var voicePtr = Native.Utf8OrNull(voice);
            try
            {
                config.ModelName = modelPtr;
                config.CacheDir = cacheDirPtr;
                config.ModelPath = modelPathPtr;
                config.Voice = voicePtr;
                Native.CheckError(Native.kjarni_speaker_new(ref config, out _handle));
            }
            finally
            {
                Marshal.FreeCoTaskMem(modelPtr);
                Marshal.FreeCoTaskMem(cacheDirPtr);
                Marshal.FreeCoTaskMem(modelPathPtr);
                Marshal.FreeCoTaskMem(voicePtr);
            }
        }

        /// <summary>
        /// English <paramref name="text"/> spoken in a voice's English. Long text is spoken a few
        /// sentences at a time and joined. A voice in another language, empty text or an unknown
        /// voice throws with <see cref="KjarniErrorCode.InvalidConfig"/>.
        /// </summary>
        /// <param name="text">The text.</param>
        /// <param name="voice">A voice, or null for the speaker's.</param>
        /// <param name="speed">Above 1 is faster; null for the speaker's.</param>
        public Speech Speak(string text, string? voice = null, float? speed = null)
        {
            ThrowIfDisposed();
            return Call(voice, speed, (ref Native.KjarniSpeakOptions o, out Native.KjarniAudio a) =>
                Native.kjarni_speaker_speak(_handle, text, ref o, out a));
        }

        /// <summary>
        /// Phonemes, as <see cref="Phonemes"/> gives them or in another language's symbols Kokoro
        /// knows, spoken in any voice.
        /// </summary>
        public Speech SpeakPhonemes(string phonemes, string? voice = null, float? speed = null)
        {
            ThrowIfDisposed();
            return Call(voice, speed, (ref Native.KjarniSpeakOptions o, out Native.KjarniAudio a) =>
                Native.kjarni_speaker_speak_phonemes(_handle, phonemes, ref o, out a));
        }

        private delegate KjarniErrorCode SpeakCall(ref Native.KjarniSpeakOptions options, out Native.KjarniAudio audio);

        private static Speech Call(string? voice, float? speed, SpeakCall call)
        {
            var voicePtr = Native.Utf8OrNull(voice);
            try
            {
                var options = new Native.KjarniSpeakOptions { Voice = voicePtr, Speed = speed ?? 0f };
                var code = call(ref options, out var audio);
                try
                {
                    Native.CheckError(code);
                    return Speech.Copy(audio.Samples, audio.Len, audio.SampleRate);
                }
                finally
                {
                    Native.kjarni_audio_free(audio);
                }
            }
            finally
            {
                Marshal.FreeCoTaskMem(voicePtr);
            }
        }

        /// <summary>
        /// English <paramref name="text"/> spoken a few sentences at a time, as <see cref="Speak"/>
        /// does: <paramref name="onPiece"/> gets each piece as soon as it is made, so playing can
        /// start before the rest is made. Return false from it to stop. An exception from it stops
        /// the speaking and is rethrown.
        /// </summary>
        public void Stream(string text, Func<Speech, bool> onPiece, string? voice = null, float? speed = null)
        {
            ThrowIfDisposed();
            var state = new StreamState(onPiece);
            var stateHandle = GCHandle.Alloc(state);
            var voicePtr = Native.Utf8OrNull(voice);
            try
            {
                var options = new Native.KjarniSpeakOptions { Voice = voicePtr, Speed = speed ?? 0f };
                var code = Native.kjarni_speaker_stream(
                    _handle, text, ref options, SpeechStream.Callback, GCHandle.ToIntPtr(stateHandle), IntPtr.Zero);
                if (state.Error != null)
                    ExceptionDispatchInfo.Capture(state.Error).Throw();
                Native.CheckError(code);
            }
            finally
            {
                stateHandle.Free();
                Marshal.FreeCoTaskMem(voicePtr);
            }
        }

        internal sealed class StreamState
        {
            public StreamState(Func<Speech, bool> handler) => Handler = handler;
            public Func<Speech, bool> Handler { get; }
            public Exception? Error { get; set; }
        }

        /// <summary>
        /// The phonemes Kokoro reads for English <paramref name="text"/> in a voice's English:
        /// American for <c>a…</c> voices, British for <c>b…</c>.
        /// </summary>
        public string Phonemes(string text, string? voice = null)
        {
            ThrowIfDisposed();
            Native.CheckError(Native.kjarni_speaker_phonemes(_handle, text, voice, out var result));
            return Native.TakeString(result);
        }

        /// <summary>
        /// Read <paramref name="word"/> as <paramref name="how"/> says, ahead of the built-in
        /// dictionaries: phonemes between slashes, such as <c>/kjˈɑɹni/</c>, or another spelling,
        /// such as <c>kyarnee</c>. The word is found as dictionary words are, capitalised or not and
        /// with endings such as <c>'s</c>. Phonemes with a symbol Kokoro has no sound for throw.
        /// Text can also give a pronunciation where a word is used: <c>[Kjarni](/kjˈɑɹni/)</c>, or
        /// <c>[read](+2)</c> for more stress.
        /// </summary>
        public void Pronounce(string word, string how)
        {
            ThrowIfDisposed();
            Native.CheckError(Native.kjarni_speaker_pronounce(_handle, word, how));
        }

        /// <summary>
        /// <see cref="Pronounce"/> for each word in a dictionary file: one word per line, then
        /// <c>/phonemes/</c> or another spelling; a line starting with <c>#</c> is skipped. A bad
        /// line adds none of the file's words.
        /// </summary>
        public void LoadLexicon(string path)
        {
            ThrowIfDisposed();
            Native.CheckError(Native.kjarni_speaker_load_lexicon(_handle, path));
        }

        /// <summary>The voices, by name: "af_heart", "bm_george" and the rest.</summary>
        public IReadOnlyList<string> Voices
        {
            get
            {
                ThrowIfDisposed();
                Native.CheckError(Native.kjarni_speaker_voices(_handle, out var array));
                try
                {
                    var output = new string[(int)array.Len];
                    for (int i = 0; i < output.Length; i++)
                    {
                        var ptr = Marshal.ReadIntPtr(array.Strings, i * IntPtr.Size);
                        output[i] = Marshal.PtrToStringUTF8(ptr) ?? "";
                    }
                    return output;
                }
                finally
                {
                    Native.kjarni_string_array_free(array);
                }
            }
        }

        /// <summary>Samples per second of the audio.</summary>
        public int SampleRate
        {
            get
            {
                ThrowIfDisposed();
                return (int)Native.kjarni_speaker_sample_rate(_handle);
            }
        }

        /// <summary>Releases the native model. The object cannot be used afterwards.</summary>
        public void Dispose()
        {
            if (!_disposed)
            {
                if (_handle != IntPtr.Zero)
                {
                    Native.kjarni_speaker_free(_handle);
                    _handle = IntPtr.Zero;
                }
                _disposed = true;
            }
            GC.SuppressFinalize(this);
        }

        /// <summary>Releases the native model if <see cref="Dispose"/> was not called.</summary>
        ~Speaker()
        {
            Dispose();
        }

        private void ThrowIfDisposed()
        {
            if (_disposed)
                throw new ObjectDisposedException(nameof(Speaker));
        }
    }

    /// <summary>
    /// The one callback native code is given for streamed speech. As with
    /// <see cref="TokenStream"/>, the handler travels in <c>user_data</c>, so this works where
    /// only delegates to static methods can be handed to native code. An exception from the
    /// handler is kept and the speaking stopped, since it cannot cross into native code.
    /// </summary>
    internal static class SpeechStream
    {
        internal static readonly Native.KjarniSpeechCallback Callback = OnPiece;

        [AOT.MonoPInvokeCallback(typeof(Native.KjarniSpeechCallback))]
        private static bool OnPiece(IntPtr samples, UIntPtr len, uint sampleRate, IntPtr userData)
        {
            var state = (Speaker.StreamState)GCHandle.FromIntPtr(userData).Target!;
            if (state.Error != null) return false;
            try
            {
                return state.Handler(Speech.Copy(samples, len, sampleRate));
            }
            catch (Exception e)
            {
                state.Error = e;
                return false;
            }
        }
    }
}
