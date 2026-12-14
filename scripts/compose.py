#!/usr/bin/env python3
"""Compose and render the original, acoustic-inspired Savanna Pride score."""
import json
import subprocess
import sys
import tempfile
import wave
from pathlib import Path

import numpy as np
import soundfile as sf

ROOT = Path(__file__).resolve().parents[1]
RATE = 32000
TAU = 2 * np.pi
# A shared D-Dorian melody: an open fifth, a questioning descent, then home.
THEME = [
    [(0, 62, 1.4), (2, 69, 1.2)],
    [(0.5, 72, 0.8), (1.5, 69, 0.9), (3, 67, 0.8)],
    [(0, 65, 1.4), (2, 64, 1.2)],
    [(0.5, 62, 2.3)],
    [(0, 67, 1.2), (2, 69, 1.3)],
    [(0.5, 71, 0.8), (1.5, 69, 0.9), (3, 65, 0.7)],
    [(0, 64, 1.4), (2, 67, 1.0)],
    [(0, 62, 2.5)],
]
SCORES = [
    ("wild", "Wind over Sungrass", 78, 32, 701),
    ("camp", "Under the Acacia", 66, 24, 702),
    ("story", "Water and Memory", 60, 24, 703),
    ("battle", "The Ridge Holds Its Breath", 108, 32, 704),
]


def hz(midi):
    return 440 * 2 ** ((midi - 69) / 12)


def smooth_noise(rng, size, width):
    return np.convolve(rng.normal(0, 1, size), np.ones(width) / width, mode="same")


class Score:
    def __init__(self, kind, bpm, bars, seed):
        self.kind = kind
        self.beat = 60 / bpm
        self.bars = bars
        self.count = round(bars * 4 * self.beat * RATE)
        self.mix = np.zeros((self.count, 2), dtype=np.float64)
        self.rng = np.random.default_rng(seed)

    def place(self, tone, start, gain, pan=0, room=0.2):
        # Circular placement carries the last phrase's room tail into bar one.
        for delay, level, position in [
            (0, 1, pan), (0.173, room, -pan),
            (0.293, room * 0.68, pan * 0.4),
            (0.431, room * 0.45, -0.5), (0.617, room * 0.28, 0.5),
            (0.887, room * 0.16, -pan),
        ]:
            indices = (round((start + delay) * RATE) + np.arange(len(tone))) % self.count
            weights = np.sqrt([(1 - position) / 2, (1 + position) / 2])
            for channel in range(2):
                np.add.at(self.mix[:, channel], indices, tone * gain * level * weights[channel])

    def pluck(self, midi, start, gain=0.1, pan=0, wood=False):
        """Damped, slightly inharmonic modes of a wooden tine or plucked string."""
        t = np.arange(round(2.6 * RATE)) / RATE
        f = hz(midi)
        tone = np.zeros_like(t)
        ratios = [1, 2.76, 5.4, 8.93] if wood else [1, 2.001, 3.006, 4.014, 5.024]
        for i, ratio in enumerate(ratios):
            decay = (2.4 if wood else 1.8) + i * 1.45
            tone += np.sin(TAU * f * ratio * t) * np.exp(-t * decay) / (1 + i) ** 1.5
        tone *= 1 - np.exp(-t * 420)
        tone *= np.minimum((2.6 - t) / 0.08, 1).clip(0, 1)
        self.place(tone, start, gain, pan, 0.26)

    def flute(self, midi, start, beats, gain=0.09, pan=-0.18):
        duration = beats * self.beat
        t = np.arange(round((duration + 0.5) * RATE)) / RATE
        vibrato = np.sin(TAU * 4.7 * t) * 0.002 * np.minimum(t / 0.55, 1)
        phase = TAU * np.cumsum(hz(midi) * (1 + vibrato)) / RATE
        tone = np.sin(phase) + 0.17 * np.sin(2 * phase) + 0.055 * np.sin(3 * phase)
        breath = smooth_noise(self.rng, len(t), 24)
        envelope = np.minimum(t / 0.14, 1) * np.minimum((duration + 0.5 - t) / 0.5, 1)
        tone = (tone + breath * 0.11) * envelope * (0.92 + 0.08 * np.sin(TAU * 1.3 * t))
        self.place(tone, start, gain, pan, 0.32)

    def strings(self, notes, start, beats, gain, pan=0):
        duration = beats * self.beat
        t = np.arange(round((duration + 1.1) * RATE)) / RATE
        envelope = np.minimum(t / 0.85, 1) * np.minimum((duration + 1.1 - t) / 1.1, 1)
        for voice, midi in enumerate(notes):
            tone = np.zeros_like(t)
            for detune in [-0.0017, 0.0013]:
                phase = TAU * hz(midi) * (1 + detune) * t
                phase += 0.11 * np.sin(TAU * (4.2 + voice * 0.23) * t)
                for harmonic in range(1, 7):
                    tone += np.sin(harmonic * phase + voice * 0.7) / harmonic ** 1.8
            self.place(tone * envelope * 0.5, start, gain,
                       np.clip(pan + (voice - 1) * 0.23, -0.7, 0.7), 0.24)

    def drum(self, start, gain, high=False, pan=0):
        duration = 0.36 if high else 0.9
        t = np.arange(round(duration * RATE)) / RATE
        f = 144 if high else 64
        phase = TAU * (f * t + (2.8 if high else 7) * (1 - np.exp(-t * 24)))
        body = np.sin(phase) * np.exp(-t * (17 if high else 7))
        body += 0.24 * np.sin(1.53 * phase) * np.exp(-t * 22)
        skin = smooth_noise(self.rng, len(t), 5) * np.exp(-t * 60) * 0.3
        envelope = (1 - np.exp(-t * 900)) * np.minimum((duration - t) / 0.035, 1)
        self.place((body + skin) * envelope, start, gain, pan, 0.1)

    def shaker(self, start, gain=0.012, pan=0.35):
        t = np.arange(round(0.12 * RATE)) / RATE
        noise = self.rng.normal(0, 0.4, len(t))
        noise -= np.convolve(noise, np.ones(13) / 13, mode="same")
        self.place(noise * np.sin(np.pi * t / 0.12) ** 2, start, gain, pan, 0.04)

    def render(self):
        chords = [(50, 57, 64, 65), (48, 55, 62, 64),
                  (43, 55, 62, 71), (50, 57, 62, 65)]
        if self.kind == "camp":
            chords = [(53, 60, 65, 69), (48, 55, 64, 67),
                      (43, 55, 62, 69), (50, 57, 62, 65)]
        for bar in range(self.bars):
            start = bar * 4 * self.beat
            section = bar // 8
            chord = chords[(bar // 2) % 4]
            jitter = float(self.rng.uniform(-0.012, 0.012))
            if bar % 2 == 0:
                gain = 0.028 if self.kind == "battle" else 0.022
                self.strings(chord[1:], start, 7, gain)
                self.pluck(chord[0] - 12, start, 0.105 if self.kind == "battle" else 0.075)
            if self.kind == "battle":
                # Four broad pulses, with a restrained triplet answer on the skins.
                for beat, gain in [(0, 0.16), (1.5, 0.095), (2, 0.135), (3.25, 0.075)]:
                    self.drum(start + beat * self.beat + jitter, gain)
                if bar % 8 not in [6, 7]:
                    for beat in [1, 1 + 2 / 3, 3, 3 + 2 / 3]:
                        self.drum(start + beat * self.beat, 0.052, True, -0.24)
                for beat in [0, 0.75, 1.5, 2.5, 3.25]:
                    self.pluck(chord[1], start + beat * self.beat, 0.068, 0.2)
                if section in [1, 3] and bar % 8 < 4:
                    for offset, midi, duration in THEME[bar % 8]:
                        self.strings([midi - 12, midi], start + offset * self.beat,
                                     duration, 0.04, -0.15)
                elif bar % 4 == 2:
                    self.flute(69, start + 0.5 * self.beat, 2, 0.042)
            elif self.kind == "story":
                # Narrative breathing space: no pulse under dialogue.
                if bar % 2 == 0:
                    self.pluck(chord[2], start + self.beat, 0.068, 0.22)
                if section != 1 or bar % 8 >= 4:
                    for offset, midi, duration in THEME[bar % 8]:
                        self.flute(midi, start + offset * self.beat,
                                   duration * 1.08, 0.072)
                if bar % 8 == 5:
                    self.strings([57, 64], start, 6, 0.018, 0.2)
            else:
                # Plucked accompaniment leaves gaps rather than a perpetual arpeggio.
                offsets = [0, 1.5, 2 + 2 / 3] if self.kind == "wild" else [0.5, 2.5]
                for n, offset in enumerate(offsets):
                    midi = chord[1 + (n + bar) % 3]
                    self.pluck(midi, start + offset * self.beat + jitter,
                               0.068 if self.kind == "wild" else 0.085,
                               0.28 if n % 2 else -0.28, wood=self.kind == "camp")
                if section % 2 == 0 and bar % 8 != 7:
                    for offset, midi, duration in THEME[bar % 8]:
                        if self.kind == "camp":
                            self.pluck(midi, start + offset * self.beat,
                                       0.085, 0.1, wood=True)
                        else:
                            self.flute(midi, start + offset * self.beat, duration, 0.08)
                elif bar % 4 == 1:
                    self.flute(69 if bar % 8 == 1 else 67, start + self.beat, 2.2, 0.06)
                if self.kind == "wild" and bar % 8 not in [6, 7]:
                    self.drum(start, 0.073)
                    if section in [1, 2]:
                        self.drum(start + 2.5 * self.beat, 0.04, True, -0.2)
                        for offset in [1 + 2 / 3, 3 + 2 / 3]:
                            self.shaker(start + offset * self.beat)
                elif self.kind == "camp" and section == 1 and bar % 2 == 0:
                    self.drum(start, 0.035)
        self.mix -= np.mean(self.mix, axis=0)
        # Fixed gentle saturation, then common headroom; no pumping compressor.
        self.mix = np.tanh(self.mix * 1.18)
        return self.mix


def encode(samples, destination, title, codec="vorbis"):
    destination.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="savanna-score-") as temporary:
        if codec == "vorbis":
            # libsndfile/libvorbis preserves the exact loop length and tail.
            source = Path(temporary) / "score.ogg"
            sf.write(source, samples, RATE, format="OGG", subtype="VORBIS")
            subprocess.run(["ffmpeg", "-hide_banner", "-loglevel", "error", "-y",
                            "-i", str(source), "-c:a", "copy",
                            "-metadata", f"title={title}", "-metadata", "artist=Savanna Pride",
                            str(destination)], check=True)
            return
        pcm = np.round(samples.clip(-1, 1) * 32767).astype("<i2")
        source = Path(temporary) / "score.wav"
        with wave.open(str(source), "wb") as audio:
            audio.setnchannels(2)
            audio.setsampwidth(2)
            audio.setframerate(RATE)
            audio.writeframes(pcm.tobytes())
        subprocess.run(["ffmpeg", "-hide_banner", "-loglevel", "error", "-y",
                        "-i", str(source), "-c:a", codec, "-strict", "-2",
                        "-q:a", "4" if codec == "vorbis" else "2",
                        "-metadata", f"title={title}", "-metadata", "artist=Savanna Pride",
                        str(destination)], check=True)


def audition(rendered):
    excerpts = []
    for (kind, _, bpm, _, _), samples in rendered:
        # Present the shared theme as well as each scene's instrumental character.
        bar = 16 if kind == "wild" else 8 if kind == "battle" else 0
        begin = round(bar * 4 * 60 / bpm * RATE)
        excerpt = samples[begin:begin + 24 * RATE].copy()
        fade = np.linspace(0, 1, RATE)
        excerpt[:RATE] *= fade[:, None]
        excerpt[-RATE:] *= fade[::-1, None]
        excerpts.append(excerpt)
    encode(np.concatenate(excerpts), ROOT / "previews/music/savanna-suite.mp3",
           "Savanna Pride — Wild / Camp / Story / Battle", "libmp3lame")


def main():
    if "--preview" in sys.argv:
        rendered = []
        for spec in SCORES:
            samples, rate = sf.read(ROOT / "assets/audio" / f"score-{spec[0]}.ogg")
            if rate != RATE:
                raise ValueError("Score sample rate must match the composer")
            rendered.append((spec, samples))
        audition(rendered)
        return
    rendered = [(spec, Score(spec[0], spec[2], spec[3], spec[4]).render()) for spec in SCORES]
    # Match perceived average level across cues while preserving attack headroom.
    for _, samples in rendered:
        rms = float(np.sqrt(np.mean(samples ** 2)))
        samples *= min(0.115 / rms, 0.72 / np.max(np.abs(samples)))
    records = []
    for (kind, title, bpm, bars, _), samples in rendered:
        path = ROOT / "assets/audio" / f"score-{kind}.ogg"
        encode(samples, path, title)
        records.append({
            "scene": kind, "title": title, "file": f"score-{kind}.ogg",
            "bpm": bpm, "bars": bars, "duration_seconds": len(samples) / RATE,
            "sample_rate": RATE, "channels": 2,
            "peak": round(float(np.max(np.abs(samples))), 6),
            "rms": round(float(np.sqrt(np.mean(samples ** 2))), 6),
            "method": "Original composition and deterministic modal/additive synthesis",
        })
    audition(rendered)
    (ROOT / "assets/audio/score.json").write_text(json.dumps(records, indent=2) + "\n")
    print(json.dumps(records, indent=2))


if __name__ == "__main__":
    main()
