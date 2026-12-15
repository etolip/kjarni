using System;
using System.Linq;
using Xunit;

namespace Kjarni.Tests
{
    public class DiarizerTests
    {
        // transformers 5.25.1's extract_speaker_dict on two_speakers.flac:
        // Kennedy, a LibriVox reader, then Kennedy again.
        private static readonly (int Speaker, float Start, float End)[] TwoSpeakerTurns =
        {
            (0, 0.32f, 2.35f), (0, 3.28f, 4.77f), (0, 5.36f, 10.64f), (1, 11.75f, 13.40f),
            (1, 15.34f, 29.00f), (0, 29.81f, 31.84f), (0, 32.79f, 34.16f), (0, 34.88f, 35.00f),
        };

        [SkippableFact]
        public void TurnsMatchTransformers()
        {
            Heavy.SkipIfSet();
            using var diarizer = new Diarizer(quiet: true);
            var d = diarizer.Diarize(Fixtures.TwoSpeakers);
            Assert.Equal(2, d.Speakers);
            Assert.InRange(d.DurationSecs, 34.95f, 35.05f);
            Assert.Equal(TwoSpeakerTurns.Length, d.Turns.Count);
            foreach (var (turn, want) in d.Turns.Zip(TwoSpeakerTurns))
            {
                Assert.Equal(want.Speaker, turn.Speaker);
                Assert.InRange(turn.Start, want.Start - 0.015f, want.Start + 0.015f);
                Assert.InRange(turn.End, want.End - 0.015f, want.End + 0.015f);
            }
            var rttm = d.ToRttm("two_speakers").Split('\n', StringSplitOptions.RemoveEmptyEntries);
            Assert.Equal(d.Turns.Count, rttm.Length);
            Assert.Equal(
                new[] { "SPEAKER", "two_speakers", "1", "11.750", "1.650", "<NA>", "<NA>", "speaker_2", "<NA>", "<NA>" },
                rttm[3].Split(' '));
        }

        [SkippableFact]
        public void KeepsToTheMostSpeakersGiven()
        {
            Heavy.SkipIfSet();
            using var diarizer = new Diarizer(maxSpeakers: 1, quiet: true);
            var d = diarizer.Diarize(Fixtures.TwoSpeakers);
            Assert.Equal(1, d.Speakers);
            Assert.All(d.Turns, t => Assert.Equal(0, t.Speaker));
        }

        [SkippableFact]
        public void SilenceHasNoSpeakers()
        {
            Heavy.SkipIfSet();
            using var diarizer = new Diarizer(quiet: true);
            var d = diarizer.Diarize(new float[16000], 16000);
            Assert.Empty(d.Turns);
            Assert.Equal(0, d.Speakers);
            Assert.Equal("", d.ToRttm());
            Assert.Throws<KjarniException>(() => diarizer.Diarize("/no/such/file.wav"));
        }

        [Fact]
        public void NoSpeakersIsRefused()
        {
            Assert.Throws<ArgumentOutOfRangeException>(() => new Diarizer(maxSpeakers: 0));
        }
    }
}
