using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;

namespace Kjarni
{
    /// <summary>One stretch of speech by one speaker.</summary>
    /// <param name="Start">Seconds from the start of the recording.</param>
    /// <param name="End">Seconds from the start of the recording.</param>
    /// <param name="Speaker">Numbered from 0 in the order speakers are first heard.</param>
    public readonly record struct SpeakerTurn(float Start, float End, int Speaker);

    /// <summary>Who speaks when in a recording.</summary>
    public sealed class Diarization
    {
        /// <summary>Sorted by start time, then speaker. Turns overlap where two talk at once.</summary>
        public IReadOnlyList<SpeakerTurn> Turns { get; }

        /// <summary>How many speakers are heard.</summary>
        public int Speakers { get; }

        /// <summary>The recording's length in seconds.</summary>
        public float DurationSecs { get; }

        internal Diarization(IReadOnlyList<SpeakerTurn> turns, int speakers, float durationSecs)
        {
            Turns = turns;
            Speakers = speakers;
            DurationSecs = durationSecs;
        }

        /// <summary>
        /// The turns as RTTM, the format pyannote and the DIHARD scoring tools read: one
        /// <c>SPEAKER</c> line a turn, speakers as <c>speaker_1</c>, <c>speaker_2</c> and so on.
        /// </summary>
        public string ToRttm(string fileId = "audio")
        {
            var size = Marshal.SizeOf<Native.KjarniSpeakerTurn>();
            var turns = Marshal.AllocHGlobal(Math.Max(1, size * Turns.Count));
            try
            {
                for (int i = 0; i < Turns.Count; i++)
                {
                    Marshal.StructureToPtr(new Native.KjarniSpeakerTurn
                    {
                        Start = Turns[i].Start,
                        End = Turns[i].End,
                        Speaker = (UIntPtr)Turns[i].Speaker,
                    }, turns + i * size, false);
                }
                var native = new Native.KjarniDiarization
                {
                    Turns = Turns.Count == 0 ? IntPtr.Zero : turns,
                    Len = (UIntPtr)Turns.Count,
                    Speakers = (UIntPtr)Speakers,
                    DurationSecs = DurationSecs,
                };
                return Native.TakeString(Native.kjarni_diarization_to_rttm(ref native, fileId));
            }
            finally
            {
                Marshal.FreeHGlobal(turns);
            }
        }

        internal static Diarization Take(Native.KjarniDiarization native)
        {
            try
            {
                var len = (int)native.Len;
                var size = Marshal.SizeOf<Native.KjarniSpeakerTurn>();
                var turns = new SpeakerTurn[len];
                for (int i = 0; i < len; i++)
                {
                    var t = Marshal.PtrToStructure<Native.KjarniSpeakerTurn>(native.Turns + i * size);
                    turns[i] = new SpeakerTurn(t.Start, t.End, (int)t.Speaker);
                }
                return new Diarization(turns, (int)native.Speakers, native.DurationSecs);
            }
            finally
            {
                Native.kjarni_diarization_free(native);
            }
        }
    }

    /// <summary>
    /// Who speaks when in a recording, without a transcript, with NVIDIA's Nemotron 3
    /// Diarization.
    /// </summary>
    /// <example>
    /// <code>
    /// using var diarizer = new Diarizer();
    /// foreach (var turn in diarizer.Diarize("meeting.wav").Turns)
    ///     Console.WriteLine($"{turn.Start:F2} - {turn.End:F2}  Speaker {turn.Speaker + 1}");
    /// </code>
    /// </example>
    public class Diarizer : IDisposable
    {
        private IntPtr _handle;
        private bool _disposed;

        /// <summary>Load the model, downloading it (about 400 MB) on first use.</summary>
        /// <param name="maxSpeakers">At most this many speakers, the ones heard longest; speech the model gives to anyone else goes to the kept speaker heard nearest it.</param>
        /// <param name="quiet">Suppress download progress.</param>
        public Diarizer(int? maxSpeakers = null, bool quiet = false)
        {
            if (maxSpeakers is < 1)
                throw new ArgumentOutOfRangeException(nameof(maxSpeakers), "maxSpeakers must be at least 1");
            var config = Native.kjarni_diarizer_config_default();
            config.MaxSpeakers = (UIntPtr)(maxSpeakers ?? 0);
            config.Quiet = quiet ? 1 : 0;
            Native.CheckError(Native.kjarni_diarizer_new(ref config, out _handle));
        }

        /// <summary>Who speaks when in an audio file (WAV, MP3, FLAC, OGG and others).</summary>
        public Diarization Diarize(string path)
        {
            ThrowIfDisposed();
            var code = Native.kjarni_diarizer_diarize_file(_handle, path, out var native);
            var result = Diarization.Take(native);
            Native.CheckError(code);
            return result;
        }

        /// <summary>Who speaks when in mono samples in -1..1 at any sample rate.</summary>
        public Diarization Diarize(float[] samples, int sampleRate)
        {
            ThrowIfDisposed();
            if (sampleRate <= 0)
                throw new ArgumentOutOfRangeException(nameof(sampleRate), "sampleRate must be above 0");
            var code = Native.kjarni_diarizer_diarize_audio(
                _handle, samples, (UIntPtr)samples.Length, (uint)sampleRate, out var native);
            var result = Diarization.Take(native);
            Native.CheckError(code);
            return result;
        }

        /// <summary>Releases the native model. The object cannot be used afterwards.</summary>
        public void Dispose()
        {
            if (!_disposed)
            {
                if (_handle != IntPtr.Zero)
                {
                    Native.kjarni_diarizer_free(_handle);
                    _handle = IntPtr.Zero;
                }
                _disposed = true;
            }
            GC.SuppressFinalize(this);
        }

        /// <summary>Releases the native model if <see cref="Dispose"/> was not called.</summary>
        ~Diarizer()
        {
            Dispose();
        }

        private void ThrowIfDisposed()
        {
            if (_disposed)
                throw new ObjectDisposedException(nameof(Diarizer));
        }
    }
}
