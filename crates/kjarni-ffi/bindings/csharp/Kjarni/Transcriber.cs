using System;
using System.Collections.Generic;
using System.Runtime.ExceptionServices;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Threading.Tasks;

namespace Kjarni
{
    /// <summary>
    /// One timed piece of a transcript, in seconds from the start.
    /// </summary>
    /// <param name="Start">Start, in seconds from the beginning of the audio.</param>
    /// <param name="End">End, in seconds from the beginning of the audio.</param>
    /// <param name="Text">What was said.</param>
    /// <param name="Speaker">Who said it, numbered from 0 in the order speakers are first
    /// heard, when the transcriber was made with <c>speakers: true</c>; otherwise null.
    /// Subtitles label a segment with a speaker as <c>Speaker 1</c>, numbered from 1.</param>
    public record TranscriptSegment(float Start, float End, string Text, int? Speaker = null)
    {
        /// <summary>
        /// The segment's words and when each was spoken, when the transcriber was made with
        /// <c>wordTimestamps: true</c> or <c>speakers: true</c>; otherwise empty.
        /// </summary>
        public IReadOnlyList<TranscriptWord> Words { get; init; } = Array.Empty<TranscriptWord>();
    }

    /// <summary>
    /// A word of a transcript and when it was spoken, in seconds from the start.
    /// </summary>
    /// <param name="Text">The word with its leading space and attached punctuation, as in its segment's text.</param>
    /// <param name="Start">Start, in seconds from the beginning of the audio.</param>
    /// <param name="End">End, in seconds from the beginning of the audio.</param>
    /// <param name="Speaker">Who said it, as in <see cref="TranscriptSegment.Speaker"/>.</param>
    /// <param name="Probability">How sure the model was of the word, 0 to 1: Whisper's mean
    /// probability of the word's tokens. Null for models that give none (Kyutai). A low one marks a
    /// word worth checking.</param>
    public record TranscriptWord(string Text, float Start, float End, int? Speaker = null, float? Probability = null);

    /// <summary>
    /// What a transcription is doing.
    /// </summary>
    public enum TranscriptionStage
    {
        /// <summary>Reading and resampling the file.</summary>
        LoadingAudio = 0,
        /// <summary>Encoding 30-second window <c>Current</c> of <c>Total</c>.</summary>
        Encoding = 1,
        /// <summary>Decoding from window <c>Current</c>, of <c>Total</c>. Most of the time
        /// goes here.</summary>
        Decoding = 2,
        /// <summary>Joining the windows' text.</summary>
        Stitching = 3,
        /// <summary>Finding who speaks, chunk <c>Current</c> of <c>Total</c>, with
        /// <c>speakers: true</c>.</summary>
        FindingSpeakers = 4,
    }

    /// <summary>
    /// How far a transcription has got.
    /// </summary>
    /// <param name="Stage">What it is doing.</param>
    /// <param name="Current">Items of this stage done, counted from 0.</param>
    /// <param name="Total">Items in this stage; 0 when not known.</param>
    public record TranscriptionProgress(TranscriptionStage Stage, int Current, int Total);

    /// <summary>
    /// The result of transcribing audio.
    /// </summary>
    /// <param name="Text">The whole transcript.</param>
    /// <param name="Language">ISO code of the language transcribed: the one given, or the one detected.</param>
    /// <param name="DurationSecs">Length of the audio.</param>
    /// <param name="Segments">The transcript split into timed pieces.</param>
    public record Transcript(string Text, string Language, float DurationSecs, TranscriptSegment[] Segments)
    {
        /// <summary>
        /// Format this transcript as SubRip (<c>.srt</c>) subtitle text.
        /// Without segments, the whole text is one cue from 0 to the duration.
        /// </summary>
        /// <returns>The formatted SRT subtitles, or an empty string if there is no speech.</returns>
        public string ToSrt() => FormatTranscript(isVtt: false);

        /// <summary>
        /// Format this transcript as WebVTT (<c>.vtt</c>) subtitle text.
        /// Without segments, the whole text is one cue from 0 to the duration.
        /// </summary>
        /// <returns>The formatted WebVTT subtitles, beginning with <c>WEBVTT</c>.</returns>
        public string ToVtt() => FormatTranscript(isVtt: true);

        /// <summary>
        /// Format timed segments as SubRip (<c>.srt</c>) subtitle text, wrapping long
        /// segments on word boundaries at 42 characters per line and 2 lines per cue.
        /// </summary>
        /// <param name="segments">Timed transcription segments.</param>
        /// <returns>The formatted SRT subtitles.</returns>
        public static string ToSrt(IReadOnlyList<TranscriptSegment> segments)
        {
            if (segments == null) throw new ArgumentNullException(nameof(segments));
            return FormatSubtitles(segments, isVtt: false);
        }

        /// <summary>
        /// Format timed segments as WebVTT (<c>.vtt</c>) subtitle text, wrapping long
        /// segments on word boundaries at 42 characters per line and 2 lines per cue.
        /// </summary>
        /// <param name="segments">Timed transcription segments.</param>
        /// <returns>The formatted WebVTT subtitles.</returns>
        public static string ToVtt(IReadOnlyList<TranscriptSegment> segments)
        {
            if (segments == null) throw new ArgumentNullException(nameof(segments));
            return FormatSubtitles(segments, isVtt: true);
        }

        private static IntPtr AllocUtf8(string? text)
        {
            if (string.IsNullOrEmpty(text)) return IntPtr.Zero;
            var byteCount = Encoding.UTF8.GetByteCount(text);
            var bytes = new byte[byteCount + 1];
            Encoding.UTF8.GetBytes(text, 0, text.Length, bytes, 0);
            var ptr = Marshal.AllocHGlobal(bytes.Length);
            Marshal.Copy(bytes, 0, ptr, bytes.Length);
            return ptr;
        }

        /// <summary>The segments as native structs; their texts are in <paramref name="textPtrs"/>, to free.</summary>
        private static Native.KjarniTranscriptionSegment[] NativeSegments(
            IReadOnlyList<TranscriptSegment> segments, List<IntPtr> textPtrs)
        {
            var nativeSegs = new Native.KjarniTranscriptionSegment[segments.Count];
            for (int i = 0; i < segments.Count; i++)
            {
                var seg = segments[i];
                var text = AllocUtf8(seg.Text);
                textPtrs.Add(text);
                nativeSegs[i] = new Native.KjarniTranscriptionSegment
                {
                    Start = seg.Start,
                    End = seg.End,
                    Text = text,
                    Speaker = seg.Speaker ?? -1,
                };
            }
            return nativeSegs;
        }

        private static void FreeAll(List<IntPtr> ptrs)
        {
            foreach (var p in ptrs)
                if (p != IntPtr.Zero) Marshal.FreeHGlobal(p);
        }

        private static string FormatSubtitles(IReadOnlyList<TranscriptSegment> segments, bool isVtt)
        {
            if (segments.Count == 0)
            {
                Native.CheckError(isVtt
                    ? Native.kjarni_transcription_to_vtt(null, UIntPtr.Zero, out var emptyPtr)
                    : Native.kjarni_transcription_to_srt(null, UIntPtr.Zero, out emptyPtr));
                return Native.TakeString(emptyPtr);
            }

            var owned = new List<IntPtr>();
            try
            {
                var nativeSegs = NativeSegments(segments, owned);
                Native.CheckError(isVtt
                    ? Native.kjarni_transcription_to_vtt(nativeSegs, (UIntPtr)nativeSegs.Length, out var resultPtr)
                    : Native.kjarni_transcription_to_srt(nativeSegs, (UIntPtr)nativeSegs.Length, out resultPtr));
                return Native.TakeString(resultPtr);
            }
            finally
            {
                FreeAll(owned);
            }
        }

        private string FormatTranscript(bool isVtt)
        {
            var segments = Segments ?? Array.Empty<TranscriptSegment>();
            var owned = new List<IntPtr>();
            var pin = default(GCHandle);
            try
            {
                var nativeSegs = NativeSegments(segments, owned);
                pin = GCHandle.Alloc(nativeSegs, GCHandleType.Pinned);
                var text = AllocUtf8(Text);
                owned.Add(text);
                var transcription = new Native.KjarniTranscription
                {
                    Text = text,
                    Language = IntPtr.Zero,
                    DurationSecs = DurationSecs,
                    Segments = nativeSegs.Length == 0 ? IntPtr.Zero : pin.AddrOfPinnedObject(),
                    Len = (UIntPtr)nativeSegs.Length,
                };
                Native.CheckError(isVtt
                    ? Native.kjarni_transcription_vtt(ref transcription, out var resultPtr)
                    : Native.kjarni_transcription_srt(ref transcription, out resultPtr));
                return Native.TakeString(resultPtr);
            }
            finally
            {
                if (pin.IsAllocated) pin.Free();
                FreeAll(owned);
            }
        }
    }

    /// <summary>
    /// Speech to text with Whisper, Kyutai or Qwen3-ASR.
    /// </summary>
    /// <example>
    /// <code>
    /// using var transcriber = new Transcriber(language: "en");
    /// var t = transcriber.TranscribeFile("meeting.wav");
    /// Console.WriteLine(t.Text);
    ///
    /// // Load a local Kyutai fine-tune (for example, an Icelandic model) for live transcription.
    /// // Leave model null: the folder's own config identifies it as Kyutai.
    /// using var liveTranscriber = new Transcriber(modelPath: "/path/to/kyutai-icelandic");
    /// using var live = liveTranscriber.Live(16000);
    /// </code>
    /// </example>
    public class Transcriber : IDisposable
    {
        private IntPtr _handle;
        private bool _disposed;

        /// <summary>
        /// Load a speech-to-text model (Whisper, Kyutai or Qwen3-ASR), downloading it on first use.
        /// </summary>
        /// <param name="model">Model name, e.g. "whisper-small" (the default), "whisper-large-v3-turbo", "whisper-large-v3", "kyutai-stt-1b-en-fr" or "qwen3-asr-0.6b".</param>
        /// <param name="language">ISO code such as "en" or "is"; null detects it from the audio.</param>
        /// <param name="translate">Translate the speech into English instead of transcribing it.</param>
        /// <param name="device">Compute device - "cpu" or "gpu".</param>
        /// <param name="quiet">Suppress progress output.</param>
        /// <param name="modelPath">A local folder holding a Whisper, Kyutai or Qwen3-ASR model, used instead of
        /// <paramref name="model"/> when given (<paramref name="model"/> is ignored). The folder's own config decides
        /// the model family: <c>config-moshi-server.toml</c> (in the folder or <c>model/</c>) or <c>config.json</c>
        /// with <c>"model_type": "stt"</c> loads Kyutai, <c>"whisper"</c> loads Whisper, and <c>"qwen3_asr"</c>
        /// loads Qwen3-ASR.</param>
        /// <param name="wordTimestamps">Time each word: segments then have <see cref="TranscriptSegment.Words"/>.</param>
        /// <param name="speakers">Say who speaks: each segment and word gets a <c>Speaker</c>, and a segment is
        /// split where its speaker changes. Loads NVIDIA's Nemotron 3 Diarization with the model (a 400 MB
        /// download on first use), and times words as <paramref name="wordTimestamps"/> does.</param>
        /// <param name="prompt">Text the model should expect, such as the names, places and terms in the
        /// recording, spelled as they should be written. Whisper reads it as if it were said just before
        /// the recording; a sentence in the style of the transcript works better than a bare list.
        /// Qwen3-ASR reads it as its context. Kyutai takes no prompt.</param>
        /// <param name="maxSpeakers">With <paramref name="speakers"/>, at most this many speakers, for a
        /// recording known to have that few: the voices heard longest are kept, and the words of the
        /// others go to whoever is heard nearest them. 0 for no limit.</param>
        public Transcriber(
            string? model = null,
            string? language = null,
            bool translate = false,
            string device = "cpu",
            bool quiet = false,
            string? modelPath = null,
            bool wordTimestamps = false,
            bool speakers = false,
            string? prompt = null,
            int maxSpeakers = 0)
        {
            var config = Native.kjarni_transcriber_config_default();
            config.Device = device == "gpu" ? KjarniDevice.Gpu : KjarniDevice.Cpu;
            config.Translate = translate ? 1 : 0;
            config.Quiet = quiet ? 1 : 0;
            config.WordTimestamps = wordTimestamps ? 1 : 0;
            config.Speakers = speakers ? 1 : 0;
            config.MaxSpeakers = maxSpeakers;

            var modelPtr = Native.Utf8OrNull(model);
            var languagePtr = Native.Utf8OrNull(language);
            var modelPathPtr = Native.Utf8OrNull(modelPath);
            var promptPtr = Native.Utf8OrNull(prompt);
            try
            {
                config.ModelPath = modelPathPtr;
                config.Prompt = promptPtr;
                if (modelPtr != IntPtr.Zero) config.ModelName = modelPtr;
                config.Language = languagePtr;
                Native.CheckError(Native.kjarni_transcriber_new(ref config, out _handle));
            }
            finally
            {
                Marshal.FreeCoTaskMem(modelPtr);
                Marshal.FreeCoTaskMem(languagePtr);
                Marshal.FreeCoTaskMem(modelPathPtr);
                Marshal.FreeCoTaskMem(promptPtr);
            }
        }

        /// <summary>
        /// Transcribe a wav, mp3, flac, ogg, oga, opus, m4a, mp4, aac, webm, weba or mkv file.
        /// </summary>
        public Transcript TranscribeFile(string path)
        {
            ThrowIfDisposed();
            Native.CheckError(Native.kjarni_transcriber_transcribe_file(_handle, path, out var raw));
            return Take(raw);
        }

        /// <summary>
        /// Transcribe a file as <see cref="TranscribeFile(string)"/> does, telling
        /// <paramref name="onProgress"/> how far it has got, on the calling thread, and
        /// stopping with <see cref="OperationCanceledException"/> when
        /// <paramref name="cancellationToken"/> is cancelled: within a token while Whisper
        /// decodes, and at the next chunk otherwise. An exception thrown by
        /// <paramref name="onProgress"/> stops the transcription and is rethrown.
        /// </summary>
        public Transcript TranscribeFile(
            string path,
            Action<TranscriptionProgress>? onProgress,
            CancellationToken cancellationToken = default)
        {
            if (path is null) throw new ArgumentNullException(nameof(path));
            return Controlled(onProgress, cancellationToken,
                (Native.KjarniTranscriptionProgressCallback? cb, IntPtr data, IntPtr cancel,
                    out Native.KjarniTranscription raw) =>
                    Native.kjarni_transcriber_transcribe_file_with(_handle, path, cb, data, cancel, out raw));
        }

        /// <summary>
        /// <see cref="TranscribeFile(string, Action{TranscriptionProgress}?, CancellationToken)"/>
        /// on a thread-pool thread. <paramref name="progress"/> is told how far it has got;
        /// a <see cref="Progress{T}"/> made on a UI thread reports back on that thread.
        /// </summary>
        public Task<Transcript> TranscribeFileAsync(
            string path,
            IProgress<TranscriptionProgress>? progress = null,
            CancellationToken cancellationToken = default) =>
            Task.Run(() => TranscribeFile(path, progress is null ? null : progress.Report, cancellationToken),
                cancellationToken);

        /// <summary>
        /// Transcribe mono samples in -1..1 at any sample rate; they are resampled to 16 kHz.
        /// </summary>
        public Transcript Transcribe(float[] samples, int sampleRate)
        {
            ThrowIfDisposed();
            if (sampleRate <= 0)
                throw new ArgumentOutOfRangeException(nameof(sampleRate), "sample rate must be positive");
            Native.CheckError(Native.kjarni_transcriber_transcribe_pcm(
                _handle, samples, (UIntPtr)samples.Length, (uint)sampleRate, out var raw));
            return Take(raw);
        }

        /// <summary>
        /// Transcribe samples as <see cref="Transcribe(float[], int)"/> does, with progress
        /// and cancellation as for
        /// <see cref="TranscribeFile(string, Action{TranscriptionProgress}?, CancellationToken)"/>.
        /// </summary>
        public Transcript Transcribe(
            float[] samples,
            int sampleRate,
            Action<TranscriptionProgress>? onProgress,
            CancellationToken cancellationToken = default)
        {
            if (samples is null) throw new ArgumentNullException(nameof(samples));
            if (sampleRate <= 0)
                throw new ArgumentOutOfRangeException(nameof(sampleRate), "sample rate must be positive");
            return Controlled(onProgress, cancellationToken,
                (Native.KjarniTranscriptionProgressCallback? cb, IntPtr data, IntPtr cancel,
                    out Native.KjarniTranscription raw) =>
                    Native.kjarni_transcriber_transcribe_pcm_with(
                        _handle, samples, (UIntPtr)samples.Length, (uint)sampleRate, cb, data, cancel, out raw));
        }

        /// <summary>
        /// <see cref="Transcribe(float[], int, Action{TranscriptionProgress}?, CancellationToken)"/>
        /// on a thread-pool thread, reporting to <paramref name="progress"/>.
        /// </summary>
        public Task<Transcript> TranscribeAsync(
            float[] samples,
            int sampleRate,
            IProgress<TranscriptionProgress>? progress = null,
            CancellationToken cancellationToken = default) =>
            Task.Run(() => Transcribe(samples, sampleRate, progress is null ? null : progress.Report,
                cancellationToken), cancellationToken);

        private delegate KjarniErrorCode ControlledCall(
            Native.KjarniTranscriptionProgressCallback? callback,
            IntPtr userData,
            IntPtr cancelToken,
            out Native.KjarniTranscription raw);

        /// <summary>
        /// Runs <paramref name="call"/> with a native cancel token tied to
        /// <paramref name="cancellationToken"/> and, when there is a handler, the progress
        /// callback with the handler's state as its user data.
        /// </summary>
        private Transcript Controlled(
            Action<TranscriptionProgress>? onProgress,
            CancellationToken cancellationToken,
            ControlledCall call)
        {
            ThrowIfDisposed();
            cancellationToken.ThrowIfCancellationRequested();
            using var token = new CancelToken();
            using var registration = cancellationToken.Register(token.Cancel);
            var state = onProgress is null ? null : new ProgressState(onProgress, token);
            var handle = state is null ? default : GCHandle.Alloc(state);
            try
            {
                var code = call(
                    state is null ? null : TranscriptionProgressStream.Callback,
                    state is null ? IntPtr.Zero : GCHandle.ToIntPtr(handle),
                    token.Handle,
                    out var raw);
                if (state?.Error is { } error)
                {
                    Native.kjarni_transcription_free(raw);
                    ExceptionDispatchInfo.Capture(error).Throw();
                }
                if (code == KjarniErrorCode.Cancelled)
                {
                    Native.kjarni_transcription_free(raw);
                    throw new OperationCanceledException(cancellationToken);
                }
                Native.CheckError(code);
                return Take(raw);
            }
            finally
            {
                if (handle.IsAllocated) handle.Free();
            }
        }

        internal sealed class ProgressState
        {
            internal ProgressState(Action<TranscriptionProgress> handler, CancelToken token)
            {
                Handler = handler;
                Token = token;
            }

            internal Action<TranscriptionProgress> Handler { get; }
            internal CancelToken Token { get; }
            internal Exception? Error { get; set; }
        }

        /// <summary>
        /// Start transcribing audio as it is recorded, such as from a microphone: push mono
        /// samples at <paramref name="sampleRate"/> as they arrive and get back the words they
        /// complete. A Kyutai model, such as "kyutai-stt-1b-en-fr", gives each word once, final,
        /// about half a second behind the speech. Whisper and Qwen3-ASR give words tentative first
        /// and final a second or more later: a push returns the newly final words, then the
        /// tentative ones, which replace the previous push's.
        /// </summary>
        public LiveTranscription Live(int sampleRate)
        {
            ThrowIfDisposed();
            if (sampleRate <= 0)
                throw new ArgumentOutOfRangeException(nameof(sampleRate), "sample rate must be positive");
            Native.CheckError(Native.kjarni_transcriber_live(_handle, (uint)sampleRate, out var live));
            return new LiveTranscription(live);
        }

        private static Transcript Take(Native.KjarniTranscription raw)
        {
            try
            {
                var len = (int)raw.Len;
                var words = new List<TranscriptWord>[len];
                for (int i = 0; i < len; i++) words[i] = new List<TranscriptWord>();
                var wordSize = Marshal.SizeOf<Native.KjarniTranscriptionWord>();
                for (int i = 0; i < (int)raw.WordsLen; i++)
                {
                    var w = Marshal.PtrToStructure<Native.KjarniTranscriptionWord>(IntPtr.Add(raw.Words, i * wordSize));
                    var segment = (int)w.Segment;
                    if (segment < len)
                        words[segment].Add(new TranscriptWord(PtrToString(w.Text), w.Start, w.End, Speaker(w.Speaker), w.Probability < 0 ? null : w.Probability));
                }
                var segments = new TranscriptSegment[len];
                var size = Marshal.SizeOf<Native.KjarniTranscriptionSegment>();
                for (int i = 0; i < len; i++)
                {
                    var s = Marshal.PtrToStructure<Native.KjarniTranscriptionSegment>(IntPtr.Add(raw.Segments, i * size));
                    segments[i] = new TranscriptSegment(s.Start, s.End, PtrToString(s.Text), Speaker(s.Speaker))
                    {
                        Words = words[i],
                    };
                }
                return new Transcript(PtrToString(raw.Text), PtrToString(raw.Language), raw.DurationSecs, segments);
            }
            finally
            {
                Native.kjarni_transcription_free(raw);
            }
        }

        private static int? Speaker(int speaker) => speaker >= 0 ? speaker : null;

        private static string PtrToString(IntPtr p) =>
            p == IntPtr.Zero ? "" : Marshal.PtrToStringUTF8(p) ?? "";

        /// <summary>Releases the native model. The object cannot be used afterwards.</summary>
        public void Dispose()
        {
            if (!_disposed)
            {
                if (_handle != IntPtr.Zero)
                {
                    Native.kjarni_transcriber_free(_handle);
                    _handle = IntPtr.Zero;
                }
                _disposed = true;
            }
            GC.SuppressFinalize(this);
        }

        /// <summary>Releases the native model if <see cref="Dispose"/> was not called.</summary>
        ~Transcriber()
        {
            Dispose();
        }

        private void ThrowIfDisposed()
        {
            if (_disposed)
                throw new ObjectDisposedException(nameof(Transcriber));
        }
    }

    /// <summary>
    /// A word heard live, and when it was spoken, in seconds from the session's start.
    /// </summary>
    public record LiveWord(string Text, float Start)
    {
        /// <summary>
        /// Whether the word is settled. Words that are not come last in a push and may
        /// still change: the next push's replace them.
        /// </summary>
        public bool IsFinal { get; init; } = true;

        /// <summary>
        /// Who said it, with speakers on: numbered from 0 in the order the session's words
        /// first name them. Null without speakers, when no one was heard, and on a word not
        /// final that the speaker model has not heard to its end. A word stays not final
        /// until it has, about a second, and its speaker then does not change.
        /// </summary>
        public int? Speaker { get; init; }
    }

    /// <summary>
    /// The one callback native code is given for transcription progress. As with
    /// <see cref="ProgressStream"/>, the handler travels in <c>user_data</c>, so this
    /// works where only delegates to static methods can be handed to native code. An
    /// exception from the handler is kept and the transcription cancelled, since it
    /// cannot cross into native code.
    /// </summary>
    internal static class TranscriptionProgressStream
    {
        internal static readonly Native.KjarniTranscriptionProgressCallback Callback = OnProgress;

        [AOT.MonoPInvokeCallback(typeof(Native.KjarniTranscriptionProgressCallback))]
        private static void OnProgress(TranscriptionStage stage, UIntPtr current, UIntPtr total, IntPtr userData)
        {
            var state = (Transcriber.ProgressState)GCHandle.FromIntPtr(userData).Target!;
            if (state.Error != null) return;
            try
            {
                state.Handler(new TranscriptionProgress(stage, (int)current, (int)total));
            }
            catch (Exception e)
            {
                state.Error = e;
                state.Token.Cancel();
            }
        }
    }

    /// <summary>
    /// A transcription fed audio as it is recorded, from <see cref="Transcriber.Live"/>.
    /// Dispose it when done; call <see cref="Finish"/> first for the words after the last
    /// of the audio.
    /// </summary>
    public sealed class LiveTranscription : IDisposable
    {
        private IntPtr _handle;

        internal LiveTranscription(IntPtr handle)
        {
            _handle = handle;
        }

        /// <summary>
        /// Add mono samples in -1..1 at the session's sample rate, any number at a time, and
        /// get the words they complete, possibly none.
        /// </summary>
        public unsafe IReadOnlyList<LiveWord> Push(ReadOnlySpan<float> samples)
        {
            ThrowIfDisposed();
            Native.KjarniLiveWords raw;
            fixed (float* ptr = samples)
            {
                Native.CheckError(Native.kjarni_live_push(_handle, ptr, (UIntPtr)samples.Length, out raw));
            }
            return Take(raw);
        }

        /// <summary>
        /// End the session and get the words still to come. Pushing afterwards throws.
        /// </summary>
        public IReadOnlyList<LiveWord> Finish()
        {
            ThrowIfDisposed();
            Native.CheckError(Native.kjarni_live_finish(_handle, out var raw));
            return Take(raw);
        }

        private static IReadOnlyList<LiveWord> Take(Native.KjarniLiveWords raw)
        {
            try
            {
                var len = (int)raw.Len;
                var words = new LiveWord[len];
                var size = Marshal.SizeOf<Native.KjarniLiveWord>();
                for (int i = 0; i < len; i++)
                {
                    var w = Marshal.PtrToStructure<Native.KjarniLiveWord>(IntPtr.Add(raw.Words, i * size));
                    words[i] = new LiveWord(
                        w.Text == IntPtr.Zero ? "" : Marshal.PtrToStringUTF8(w.Text) ?? "", w.Start)
                    {
                        IsFinal = w.IsFinal,
                        Speaker = w.Speaker >= 0 ? w.Speaker : null,
                    };
                }
                return words;
            }
            finally
            {
                Native.kjarni_live_words_free(raw);
            }
        }

        /// <summary>Releases the session.</summary>
        public void Dispose()
        {
            if (_handle != IntPtr.Zero)
            {
                Native.kjarni_live_free(_handle);
                _handle = IntPtr.Zero;
            }
            GC.SuppressFinalize(this);
        }

        /// <summary>Releases the session if <see cref="Dispose"/> was not called.</summary>
        ~LiveTranscription()
        {
            Dispose();
        }

        private void ThrowIfDisposed()
        {
            if (_handle == IntPtr.Zero)
                throw new ObjectDisposedException(nameof(LiveTranscription));
        }
    }
}
