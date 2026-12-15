using System;
using System.IO;
using System.Linq;
using Xunit;
using Kjarni;

namespace Kjarni.Tests
{
    public class SpeakerTests
    {
        /// <summary>The tiny random Kokoro kjarni-models tests with, with no dictionaries.</summary>
        private static string TinyModel() =>
            Path.Combine(Fixtures.RepoRoot, "crates", "kjarni-models", "src", "models", "kokoro", "testdata");

        private static Speaker TinyA() =>
            new Speaker(modelPath: TinyModel(), voice: "tiny_a", fallback: false, quiet: true);

        [Fact]
        public void PhonemesSpeakInAnyVoiceFromAFolder()
        {
            using var speaker = TinyA();
            Assert.Equal(new[] { "tiny_a", "tiny_b" }, speaker.Voices);

            var speech = speaker.SpeakPhonemes("həlˈO wˈɜɹld.");
            Assert.Equal(24_000, speech.SampleRate);
            Assert.True(speech.Duration.TotalSeconds > 0);
            Assert.Equal(44 + 2 * speech.Samples.Length, speech.ToWav().Length);

            var again = speaker.SpeakPhonemes("həlˈO wˈɜɹld.");
            Assert.Equal(speech.Samples, again.Samples);

            var fast = speaker.SpeakPhonemes("həlˈO wˈɜɹld.", speed: 2f);
            Assert.True(fast.Samples.Length < speech.Samples.Length);

            var other = speaker.SpeakPhonemes("həlˈO wˈɜɹld.", voice: "tiny_b");
            Assert.NotEqual(speech.Samples, other.Samples);
        }

        [Fact]
        public void BadVoicesSpeedsAndTextAreErrors()
        {
            using var speaker = TinyA();

            var unknown = Assert.Throws<KjarniException>(() => speaker.SpeakPhonemes("ɐ", voice: "af_nobody"));
            Assert.Equal(KjarniErrorCode.InvalidConfig, unknown.ErrorCode);

            // A speed of 0 or below means "the speaker's default" at the C API boundary, so
            // only a non-finite speed can be tested as invalid through this binding.
            var nan = Assert.Throws<KjarniException>(() => speaker.SpeakPhonemes("ɐ", speed: float.NaN));
            Assert.Equal(KjarniErrorCode.InvalidConfig, nan.ErrorCode);

            var empty = Assert.Throws<KjarniException>(() => speaker.SpeakPhonemes("  "));
            Assert.Equal(KjarniErrorCode.InvalidConfig, empty.ErrorCode);

            // Text needs a voice in a language Kjarni reads, and the dictionaries.
            var text = Assert.Throws<KjarniException>(() => speaker.Speak("Hello."));
            Assert.Equal(KjarniErrorCode.InvalidConfig, text.ErrorCode);
        }

        [Fact]
        public void AModelThatDoesNotSpeakIsRefused()
        {
            var e = Assert.Throws<KjarniException>(() => new Speaker(model: "minilm-l6-v2", quiet: true));
            Assert.Equal(KjarniErrorCode.InvalidConfig, e.ErrorCode);
        }

        [Fact]
        public void PronunciationsAreChecked()
        {
            using var speaker = TinyA();
            speaker.Pronounce("Kjarni", "/kjˈɑɹni/");
            var e = Assert.Throws<KjarniException>(() => speaker.Pronounce("Kjarni", "/kjˈɑɹnʏ/"));
            Assert.Equal(KjarniErrorCode.InvalidConfig, e.ErrorCode);
            Assert.Contains("'ʏ'", e.Message);
            var missing = Assert.Throws<KjarniException>(
                () => speaker.LoadLexicon(Path.Combine(TinyModel(), "missing.txt")));
            Assert.Equal(KjarniErrorCode.InvalidConfig, missing.ErrorCode);
        }

        [SkippableFact]
        public void WordsAreReadAsGiven()
        {
            Heavy.SkipIfSet();
            var file = Path.GetTempFileName();
            try
            {
                File.WriteAllText(file, "# names\nKokoro  /kˈOkəɹO/\nNguyen  win\n");
                using var speaker = new Speaker(fallback: false, quiet: true);
                speaker.LoadLexicon(file);
                speaker.Pronounce("Kjarni", "/kjˈɑɹni/");
                Assert.Equal(
                    "kˈOkəɹOz vˈYs ɹˈidz kjˈɑɹni ænd wˈɪn.",
                    speaker.Phonemes("Kokoro's voice reads Kjarni and Nguyen."));
                Assert.Equal(
                    "ˌI ɹˈɛd əbˈWt kˈOkəɹO.",
                    speaker.Phonemes("I [read](+2) about [Kokoro](/kˈOkəɹO/)."));
            }
            finally
            {
                File.Delete(file);
            }
        }

        [SkippableFact]
        public void SpeaksEnglishInAmericanAndBritishVoices()
        {
            Heavy.SkipIfSet();
            using var speaker = new Speaker(fallback: false, quiet: true);
            Assert.Equal(54, speaker.Voices.Count);
            Assert.Equal("həlˈO wˈɜɹld.", speaker.Phonemes("Hello world."));

            var speech = speaker.Speak("Hello world.");
            Assert.InRange(speech.Duration.TotalSeconds, 1.0, 3.0);

            var british = speaker.Speak("Hello world.", voice: "bm_george");
            Assert.NotEqual(speech.Samples, british.Samples);
        }
    }
}
