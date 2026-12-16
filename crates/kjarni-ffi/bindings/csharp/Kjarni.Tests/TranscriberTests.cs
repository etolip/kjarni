using System.Threading.Tasks;
using System.Threading;
using System;
using System.Collections.Generic;
using System.Linq;
using Xunit;

namespace Kjarni.Tests
{
    public class TranscriberTests
    {
        // Lazy, so a skipped test never loads the model.
        private static readonly Lazy<Transcriber> Shared = new Lazy<Transcriber>(() => new Transcriber(language: "en", quiet: true));
        private static Transcriber _transcriber => Shared.Value;

        [SkippableFact]
        public void TranscribesAWavFile()
        {
            Heavy.SkipIfSet();
            var t = _transcriber.TranscribeFile(Fixtures.SpeechWav);
            Assert.False(string.IsNullOrWhiteSpace(t.Text));
            Assert.Equal("en", t.Language);
            Assert.True(t.DurationSecs > 0);
            Assert.NotEmpty(t.Segments);
            Assert.All(t.Segments, s => Assert.True(s.End >= s.Start));
        }

        [SkippableFact]
        public void AcceptsPcmAtAnotherSampleRate()
        {
            Heavy.SkipIfSet();
            // A second of silence at 8 kHz exercises resampling.
            var t = _transcriber.Transcribe(new float[8000], 8000);
            Assert.NotNull(t.Text);
        }

        [SkippableFact]
        public void RejectsBadInput()
        {
            Heavy.SkipIfSet();
            Assert.Throws<ArgumentOutOfRangeException>(() => _transcriber.Transcribe(new float[100], 0));
            Assert.Throws<KjarniException>(() => _transcriber.TranscribeFile("/no/such/file.wav"));
        }

        [SkippableFact]
        public void ThrowsAfterDispose()
        {
            Heavy.SkipIfSet();
            var t = new Transcriber(language: "en", quiet: true);
            t.Dispose();
            Assert.Throws<ObjectDisposedException>(() => t.TranscribeFile(Fixtures.SpeechWav));
        }

        /// <summary>whisper-small's final words with the Kennedy clip pushed 20 ms at a time.</summary>
        internal const string WhisperLiveKennedy = "And so, my fellow Americans. ask not. what your country can do for you. ask what you can do for your country.";

        [SkippableFact]
        public void LiveWordsComeTentativeThenFinal()
        {
            Heavy.SkipIfSet();
            var (samples, rate) = ReadWav(Fixtures.SpeechWav);
            var finals = new List<LiveWord>();
            int tentativePushes = 0;
            using (var live = _transcriber.Live(rate))
            {
                int block = rate / 50;
                for (int i = 0; i < samples.Length; i += block)
                {
                    var got = live.Push(samples.AsSpan(i, Math.Min(block, samples.Length - i)));
                    if (got.Any(w => !w.IsFinal)) tentativePushes++;
                    finals.AddRange(got.Where(w => w.IsFinal));
                }
                finals.AddRange(live.Finish());
            }
            Assert.Equal(WhisperLiveKennedy, string.Join(" ", finals.Select(w => w.Text)));
            Assert.True(tentativePushes > 0);
        }

        private static readonly Lazy<Transcriber> Kyutai =
            new Lazy<Transcriber>(() => new Transcriber("kyutai-stt-1b-en-fr", quiet: true));

        /// <summary>The fixture, a 16-bit mono WAV, as floats in -1..1.</summary>
        internal static (float[] Samples, int Rate) ReadWav(string path)
        {
            var bytes = System.IO.File.ReadAllBytes(path);
            int pos = 12, rate = 0;
            while (pos + 8 <= bytes.Length)
            {
                var id = System.Text.Encoding.ASCII.GetString(bytes, pos, 4);
                var size = BitConverter.ToInt32(bytes, pos + 4);
                if (id == "fmt ") rate = BitConverter.ToInt32(bytes, pos + 12);
                if (id == "data")
                {
                    var samples = new float[size / 2];
                    for (int i = 0; i < samples.Length; i++)
                        samples[i] = BitConverter.ToInt16(bytes, pos + 8 + 2 * i) / 32768f;
                    return (samples, rate);
                }
                pos += 8 + size;
            }
            throw new InvalidOperationException("no data chunk");
        }

        [SkippableFact]
        public void LivePushedAudioGivesWordsAsItGoes()
        {
            Heavy.SkipIfSet();
            var (samples, rate) = ReadWav(Fixtures.SpeechWav);
            var words = new List<LiveWord>();
            int pushesWithWords = 0;
            using (var live = Kyutai.Value.Live(rate))
            {
                int block = rate / 50;
                for (int i = 0; i < samples.Length; i += block)
                {
                    var got = live.Push(samples.AsSpan(i, Math.Min(block, samples.Length - i)));
                    if (got.Count > 0) pushesWithWords++;
                    words.AddRange(got);
                }
                words.AddRange(live.Finish());
                Assert.Throws<KjarniException>(() => live.Push(new float[10]));
            }
            Assert.Equal(
                "And so, my fellow Americans, ask not what your country can do for you. Ask what you can do for your country.",
                string.Join(" ", words.Select(w => w.Text)));
            Assert.True(pushesWithWords > 5, $"{pushesWithWords} pushes gave words");
            Assert.Equal(words.Select(w => w.Start).OrderBy(s => s), words.Select(w => w.Start));
        }

        /// <summary>
        /// One voice with speakers on: every final word is speaker 0, and words wait as
        /// not final until the speaker model has heard them.
        /// </summary>
        [SkippableFact]
        public void LiveSpeakersLabelEachFinalWord()
        {
            Heavy.SkipIfSet();
            var (samples, rate) = ReadWav(Fixtures.SpeechWav);
            using var transcriber = new Transcriber("kyutai-stt-1b-en-fr", quiet: true, speakers: true);
            var finals = new List<LiveWord>();
            int waiting = 0;
            using (var live = transcriber.Live(rate))
            {
                int block = rate / 50;
                for (int i = 0; i < samples.Length; i += block)
                {
                    var got = live.Push(samples.AsSpan(i, Math.Min(block, samples.Length - i)));
                    waiting += got.Count(w => !w.IsFinal);
                    finals.AddRange(got.Where(w => w.IsFinal));
                }
                finals.AddRange(live.Finish());
            }
            Assert.Equal(
                "And so, my fellow Americans, ask not what your country can do for you. Ask what you can do for your country.",
                string.Join(" ", finals.Select(w => w.Text)));
            Assert.All(finals, w => Assert.Equal(0, w.Speaker));
            Assert.True(waiting > 0, "no word waited for its speaker");
        }

        [SkippableFact]
        public void LiveRejectsBadInputAndUseAfterDispose()
        {
            Heavy.SkipIfSet();
            Assert.Throws<ArgumentOutOfRangeException>(() => Kyutai.Value.Live(0));
            var live = Kyutai.Value.Live(16000);
            live.Dispose();
            live.Dispose();
            Assert.Throws<ObjectDisposedException>(() => live.Push(new float[1]));
        }

        [Fact]
        public void NativeStructsMatchTheCLayout()
        {
            // The sizes the C API's structs have on a 64-bit build; a field added on one
            // side only shifts every segment after the first.
            Skip.IfNot(IntPtr.Size == 8, "sizes are for 64-bit builds");
            Assert.Equal(24, System.Runtime.InteropServices.Marshal.SizeOf<Native.KjarniTranscriptionSegment>());
            Assert.Equal(32, System.Runtime.InteropServices.Marshal.SizeOf<Native.KjarniTranscriptionWord>());
            Assert.Equal(56, System.Runtime.InteropServices.Marshal.SizeOf<Native.KjarniTranscription>());
            Assert.Equal(64, System.Runtime.InteropServices.Marshal.SizeOf<Native.KjarniTranscriberConfig>());
        }

        [Fact]
        public void SubtitlesNameEachSegmentsSpeaker()
        {
            var segs = new[]
            {
                new TranscriptSegment(0f, 1.5f, " Ask not.", Speaker: 0),
                new TranscriptSegment(1.5f, 3f, " Four score.", Speaker: 1),
                new TranscriptSegment(3f, 4f, " Hm."),
            };
            Assert.Equal(
                "1\n00:00:00,000 --> 00:00:01,500\nSpeaker 1: Ask not.\n\n" +
                "2\n00:00:01,500 --> 00:00:03,000\nSpeaker 2: Four score.\n\n" +
                "3\n00:00:03,000 --> 00:00:04,000\nHm.\n\n",
                Transcript.ToSrt(segs));
            Assert.Equal(
                "WEBVTT\n\n00:00:00.000 --> 00:00:01.500\n<v Speaker 1>Ask not.\n\n" +
                "00:00:01.500 --> 00:00:03.000\n<v Speaker 2>Four score.\n\n" +
                "00:00:03.000 --> 00:00:04.000\nHm.\n\n",
                Transcript.ToVtt(segs));
        }

        [SkippableFact]
        public void SaysWhoSpeaksEachWord()
        {
            Heavy.SkipIfSet();
            using var transcriber = new Transcriber(language: "en", quiet: true, speakers: true);
            var t = transcriber.TranscribeFile(Fixtures.TwoSpeakers);
            Assert.All(t.Segments, s =>
            {
                Assert.NotNull(s.Speaker);
                Assert.NotEmpty(s.Words);
                Assert.All(s.Words, w => Assert.Equal(s.Speaker, w.Speaker));
            });
            // Kennedy, the reader, then Kennedy again.
            var turns = new List<int>();
            foreach (var s in t.Segments)
                if (turns.Count == 0 || turns[^1] != s.Speaker!.Value) turns.Add(s.Speaker!.Value);
            Assert.Equal(new[] { 0, 1, 0 }, turns);
            var words = t.Segments.SelectMany(s => s.Words).ToList();
            Assert.Contains(words, w => w.Text == " country." && w.Speaker == 0);
            Assert.True(words.Zip(words.Skip(1)).All(p => p.First.Start <= p.Second.Start));
        }

        [SkippableFact]
        public void WordsCarryHowSureTheModelWas()
        {
            Heavy.SkipIfSet();
            using var transcriber = new Transcriber(language: "en", quiet: true, wordTimestamps: true);
            var words = transcriber.TranscribeFile(Fixtures.SpeechWav).Segments.SelectMany(s => s.Words).ToList();
            Assert.NotEmpty(words);
            Assert.All(words, w => Assert.InRange(w.Probability!.Value, 0f, 1f));
            Assert.Contains(words, w => w.Probability > 0.9f);
        }

        [SkippableFact]
        public void APromptSpellsANameAsGiven()
        {
            Heavy.SkipIfSet();
            using var plain = new Transcriber(language: "en", quiet: true);
            Assert.Contains("LibriVox", plain.TranscribeFile(Fixtures.Gettysburg).Text);
            using var prompted = new Transcriber(language: "en", quiet: true, prompt: "Read by Jon for LibreVox.");
            Assert.Contains("This is a LibreVox recording.", prompted.TranscribeFile(Fixtures.Gettysburg).Text);
        }

        [SkippableFact]
        public void KeepsToTheMostSpeakersGiven()
        {
            Heavy.SkipIfSet();
            using var transcriber = new Transcriber(language: "en", quiet: true, speakers: true, maxSpeakers: 1);
            var t = transcriber.TranscribeFile(Fixtures.TwoSpeakers);
            Assert.All(t.Segments.SelectMany(s => s.Words), w => Assert.Equal(0, w.Speaker));
        }

        [Fact]
        public void ASpeakerLimitWithoutSpeakersIsRefused()
        {
            var e = Assert.Throws<KjarniException>(() => new Transcriber(quiet: true, maxSpeakers: 2));
            Assert.Contains("max_speakers needs speakers", e.Message);
        }

        [SkippableFact]
        public async Task ReportsProgressAndStopsWhenCancelled()
        {
            Heavy.SkipIfSet();
            using var transcriber = new Transcriber(language: "en", quiet: true, speakers: true);

            var stages = new List<TranscriptionStage>();
            var t = transcriber.TranscribeFile(Fixtures.TwoSpeakers, p => stages.Add(p.Stage));
            Assert.NotEmpty(t.Segments);
            foreach (var stage in Enum.GetValues(typeof(TranscriptionStage)).Cast<TranscriptionStage>())
                Assert.Contains(stage, stages);

            // Cancelled once decoding starts: it stops well before the end.
            using (var cts = new CancellationTokenSource())
            {
                var seen = new List<TranscriptionStage>();
                Assert.Throws<OperationCanceledException>(() => transcriber.TranscribeFile(
                    Fixtures.TwoSpeakers,
                    p =>
                    {
                        seen.Add(p.Stage);
                        if (p.Stage == TranscriptionStage.Decoding) cts.Cancel();
                    },
                    cts.Token));
                Assert.DoesNotContain(TranscriptionStage.FindingSpeakers, seen);
            }

            // A handler's exception stops the work and comes back as itself.
            var thrown = Assert.Throws<InvalidOperationException>(() => transcriber.TranscribeFile(
                Fixtures.TwoSpeakers, _ => throw new InvalidOperationException("from the handler")));
            Assert.Equal("from the handler", thrown.Message);

            // A token cancelled up front stops it before it starts.
            using (var cancelled = new CancellationTokenSource())
            {
                cancelled.Cancel();
                await Assert.ThrowsAnyAsync<OperationCanceledException>(() =>
                    transcriber.TranscribeFileAsync(Fixtures.TwoSpeakers, null, cancelled.Token));
            }

            // And the transcriber still works, asynchronously, reporting progress.
            var reported = 0;
            var again = await transcriber.TranscribeFileAsync(
                Fixtures.TwoSpeakers, new SyncProgress(_ => Interlocked.Increment(ref reported)));
            Assert.Equal(t.Text, again.Text);
            Assert.True(reported > 0);
        }

        /// <summary>Reports on the calling thread, unlike <see cref="Progress{T}"/>.</summary>
        private sealed class SyncProgress : IProgress<TranscriptionProgress>
        {
            private readonly Action<TranscriptionProgress> _report;
            public SyncProgress(Action<TranscriptionProgress> report) => _report = report;
            public void Report(TranscriptionProgress value) => _report(value);
        }

        [Fact]
        public void EmptySegmentsProduceEmptySrtAndVttHeader()
        {
            Assert.Equal("", Transcript.ToSrt(Array.Empty<TranscriptSegment>()));
            Assert.Equal("WEBVTT\n\n", Transcript.ToVtt(Array.Empty<TranscriptSegment>()));
        }

        [Fact]
        public void ShortAndEmptySegmentsAreSkippedWithoutGaps()
        {
            var segs = new[]
            {
                new TranscriptSegment(0.0f, 1.5f, "  Hello there. "),
                new TranscriptSegment(1.5f, 2.0f, "  \n\t  "),
                new TranscriptSegment(61.25f, 3725.004f, " General\n\tKenobi. "),
            };
            Assert.Equal(
                "1\n00:00:00,000 --> 00:00:01,500\nHello there.\n\n" +
                "2\n00:01:01,250 --> 01:02:05,004\nGeneral Kenobi.\n\n",
                Transcript.ToSrt(segs));
            Assert.Equal(
                "WEBVTT\n\n" +
                "00:00:00.000 --> 00:00:01.500\nHello there.\n\n" +
                "00:01:01.250 --> 01:02:05.004\nGeneral Kenobi.\n\n",
                Transcript.ToVtt(segs));
        }

        [Fact]
        public void WrapsLongSegmentOver42CharsIntoTwoLines()
        {
            var segs = new[]
            {
                new TranscriptSegment(0.0f, 4.0f, "This is a moderately long subtitle line that should wrap onto two lines."),
            };
            Assert.Equal(
                "1\n00:00:00,000 --> 00:00:04,000\n" +
                "This is a moderately long subtitle line\n" +
                "that should wrap onto two lines.\n\n",
                Transcript.ToSrt(segs));
        }

        [Fact]
        public void SplitsVeryLongSegmentIntoMultipleCuesProportionally()
        {
            var segs = new[]
            {
                new TranscriptSegment(
                    10.0f,
                    20.0f,
                    "Alpha bravo charlie delta echo foxtrot golf " +
                    "hotel india juliet kilo lima mike november " +
                    "oscar papa quebec."),
            };
            Assert.Equal(
                "1\n00:00:10,000 --> 00:00:17,404\n" +
                "Alpha bravo charlie delta echo foxtrot\n" +
                "golf hotel india juliet kilo lima mike\n\n" +
                "2\n00:00:17,404 --> 00:00:20,000\n" +
                "november oscar papa quebec.\n\n",
                Transcript.ToSrt(segs));
        }

        [Fact]
        public void KeepsSingleWordOver42CharsIntact()
        {
            const string longWord = "supercalifragilisticexpialidociousandmorewords";
            var segs = new[] { new TranscriptSegment(0.0f, 6.0f, $"Prefix {longWord} suffix") };
            Assert.Equal(
                $"1\n00:00:00,000 --> 00:00:05,390\nPrefix\n{longWord}\n\n" +
                "2\n00:00:05,390 --> 00:00:06,000\nsuffix\n\n",
                Transcript.ToSrt(segs));
        }

        [Fact]
        public void CountsUnicodeScalarCharactersNotUtf16CodeUnits()
        {
            const string line = "Þórður sagði halló við alla í Reykjavík í";
            var segs = new[] { new TranscriptSegment(0.0f, 3.0f, $"{line} dag.") };
            Assert.Equal(
                $"1\n00:00:00,000 --> 00:00:03,000\n{line}\ndag.\n\n",
                Transcript.ToSrt(segs));

            // Surrogate pair (U+1F600) is 2 UTF-16 chars in C#, but 1 Unicode scalar.
            var emojiLine = new string('\u0061', 41); // 41 * 'a'
            var emojiSeg = new[] { new TranscriptSegment(0.0f, 2.0f, $"{emojiLine} \U0001F600") };
            Assert.Equal(
                $"1\n00:00:00,000 --> 00:00:02,000\n{emojiLine}\n\U0001F600\n\n",
                Transcript.ToSrt(emojiSeg));

            var exact42 = new string('a', 40) + " \U0001F600"; // 40 + 1 + 1 = 42 Unicode chars (43 UTF-16 units)
            Assert.Equal(
                $"1\n00:00:00,000 --> 00:00:02,000\n{exact42}\n\n",
                Transcript.ToSrt(new[] { new TranscriptSegment(0.0f, 2.0f, exact42) }));
        }

        [Fact]
        public void HandlesTimestampRoundingAndBounds()
        {
            var segs = new[]
            {
                new TranscriptSegment(0.0f, 0.9996f, "Rounding up."),
                new TranscriptSegment(float.NaN, float.PositiveInfinity, "Non-finite."),
                new TranscriptSegment(-2.5f, -1.0f, "Negative."),
                new TranscriptSegment(5.0f, 3.0f, "Reversed."),
            };
            Assert.Equal(
                "1\n00:00:00,000 --> 00:00:01,000\nRounding up.\n\n" +
                "2\n00:00:00,000 --> 00:00:00,000\nNon-finite.\n\n" +
                "3\n00:00:00,000 --> 00:00:00,000\nNegative.\n\n" +
                "4\n00:00:05,000 --> 00:00:05,000\nReversed.\n\n",
                Transcript.ToSrt(segs));
        }

        [Fact]
        public void VttEscapesArrowInCueText()
        {
            var segs = new[] { new TranscriptSegment(0.0f, 2.0f, "From A --> B and x-->y") };
            Assert.Equal(
                "WEBVTT\n\n00:00:00.000 --> 00:00:02.000\nFrom A -- > B and x-- >y\n\n",
                Transcript.ToVtt(segs));
        }

        [Fact]
        public void TranscriptMethodsFallbackWhenSegmentsEmpty()
        {
            var transcript = new Transcript("  Just full text. ", "en", 4.5f, Array.Empty<TranscriptSegment>());
            Assert.Equal("1\n00:00:00,000 --> 00:00:04,500\nJust full text.\n\n", transcript.ToSrt());
            Assert.Equal("WEBVTT\n\n00:00:00.000 --> 00:00:04.500\nJust full text.\n\n", transcript.ToVtt());

            var empty = new Transcript("   ", "en", 1.0f, Array.Empty<TranscriptSegment>());
            Assert.Equal("", empty.ToSrt());
            Assert.Equal("WEBVTT\n\n", empty.ToVtt());

            foreach (var bad in new[] { float.NaN, float.PositiveInfinity, -2f })
            {
                var t = new Transcript("Hi.", "en", bad, Array.Empty<TranscriptSegment>());
                Assert.Equal("1\n00:00:00,000 --> 00:00:00,000\nHi.\n\n", t.ToSrt());
            }
            var timed = new Transcript("ignored", "en", 9f, new[] { new TranscriptSegment(0f, 1f, "One.") });
            Assert.Equal("1\n00:00:00,000 --> 00:00:01,000\nOne.\n\n", timed.ToSrt());
        }
    }
}
