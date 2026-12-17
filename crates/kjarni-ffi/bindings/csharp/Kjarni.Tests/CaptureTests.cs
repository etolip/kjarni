using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using Xunit;

namespace Kjarni.Tests
{
    public class CaptureTests
    {
        /// <summary>Half a second of a 440 Hz tone at a quarter of full scale, as 16-bit
        /// mono WAV at 16 kHz.</summary>
        private static string WriteTone(string dir)
        {
            const int rate = 16000, n = 8000;
            var path = Path.Combine(dir, "tone.wav");
            using var w = new BinaryWriter(File.Create(path));
            w.Write("RIFF"u8.ToArray()); w.Write(36 + n * 2); w.Write("WAVE"u8.ToArray());
            w.Write("fmt "u8.ToArray()); w.Write(16); w.Write((short)1); w.Write((short)1);
            w.Write(rate); w.Write(rate * 2); w.Write((short)2); w.Write((short)16);
            w.Write("data"u8.ToArray()); w.Write(n * 2);
            for (int i = 0; i < n; i++)
                w.Write((short)Math.Round(8192 * Math.Sin(2 * Math.PI * 440 * i / rate)));
            return path;
        }

        private static string TempDir()
        {
            var dir = Path.Combine(Path.GetTempPath(), "kjarni-capture-" + Guid.NewGuid());
            Directory.CreateDirectory(dir);
            return dir;
        }

        [Fact]
        public void AFilePlaysBackUntilItEnds()
        {
            var dir = TempDir();
            try
            {
                var tone = WriteTone(dir);
                var wav = Path.Combine(dir, "out.wav");
                var got = new List<float>();
                using (var capture = new Capture(AudioSource.File, tone, 16000, wav))
                {
                    Assert.Equal(16000, capture.SampleRate);
                    Assert.Equal(tone, capture.DeviceName);
                    while (capture.Read(TimeSpan.FromSeconds(5)) is { } samples)
                        got.AddRange(samples);
                    Assert.Null(capture.Read(TimeSpan.Zero));
                    capture.Stop();
                }
                Assert.Equal(8000, got.Count);
                Assert.InRange(got.Max(), 0.24f, 0.26f);
                Assert.Equal(44 + 8000 * 2, new FileInfo(wav).Length);
            }
            finally
            {
                Directory.Delete(dir, true);
            }
        }

        [Fact]
        public void ReadsIntoASpanAtTheRateAskedFor()
        {
            var dir = TempDir();
            try
            {
                using var capture = new Capture(AudioSource.File, WriteTone(dir), sampleRate: 24000);
                var buffer = new float[100];
                int total = 0, n;
                while ((n = capture.Read(buffer, TimeSpan.FromSeconds(5))) >= 0)
                {
                    Assert.InRange(n, 0, 100);
                    total += n;
                }
                Assert.Equal(12000, total);
            }
            finally
            {
                Directory.Delete(dir, true);
            }
        }

        [Fact]
        public void AStoppedCaptureEnds()
        {
            var dir = TempDir();
            try
            {
                using var capture = new Capture(AudioSource.File, WriteTone(dir));
                Assert.Empty(capture.Read(TimeSpan.Zero)!);
                capture.Stop();
                while (capture.Read(TimeSpan.FromSeconds(1)) != null) { }
            }
            finally
            {
                Directory.Delete(dir, true);
            }
        }

        [Fact]
        public void BadSourcesThrowWithAReason()
        {
            var e = Assert.Throws<KjarniException>(() => new Capture(AudioSource.File, "/nonexistent/x.wav"));
            Assert.Equal(KjarniErrorCode.InvalidConfig, e.ErrorCode);
            Assert.Contains("could not read", e.Message);
            if (RuntimeInformation.IsOSPlatform(OSPlatform.Linux))
            {
                e = Assert.Throws<KjarniException>(() => new Capture(AudioSource.Microphone, "no-such-microphone-anywhere"));
                Assert.Equal(KjarniErrorCode.DeviceLost, e.ErrorCode);
            }
            Assert.Throws<ArgumentOutOfRangeException>(() => new Capture(sampleRate: 0));
            Assert.Empty(Capture.Devices(AudioSource.File));
        }

        [Fact]
        public void ADisposedCaptureThrows()
        {
            var dir = TempDir();
            try
            {
                var capture = new Capture(AudioSource.File, WriteTone(dir));
                capture.Dispose();
                capture.Dispose();
                Assert.Throws<ObjectDisposedException>(() => capture.Read(TimeSpan.Zero));
            }
            finally
            {
                Directory.Delete(dir, true);
            }
        }
    }
}
