#!/usr/bin/env python3
"""Render the original 32-bar score 'Dawn over Sungrass' as a seamless stereo loop."""
import json
import subprocess
import tempfile
import wave
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[1]
RATE = 32000
BEAT = 60 / 72
LENGTH = 32 * 4 * BEAT
COUNT = round(LENGTH * RATE)
mix = np.zeros((COUNT, 2), dtype=np.float64)
rng = np.random.default_rng(6721428)


def hz(midi):
    return 440 * 2 ** ((midi - 69) / 12)


def place(samples, start, gain, pan=0):
    """Wrap reverb tails into the start so the musical loop has no hard cut."""
    indices = (round(start * RATE) + np.arange(len(samples))) % COUNT
    for channel, weight in enumerate([np.sqrt((1 - pan) / 2), np.sqrt((1 + pan) / 2)]):
        np.add.at(mix[:, channel], indices, samples * gain * weight)


def pluck(midi, start, gain, pan):
    t = np.arange(round(3.8 * RATE)) / RATE
    f = hz(midi)
    envelope = (1 - np.exp(-t * 110)) * np.exp(-t * 2.2)
    tone = (np.sin(2 * np.pi * f * t) + .26 * np.sin(2 * np.pi * f * 2.003 * t)
            + .08 * np.sin(2 * np.pi * f * 3.99 * t)) * envelope
    place(tone, start, gain, pan)
    for delay, attenuation in [(.31, .22), (.57, .13), (.83, .07)]:
        place(tone, start + delay, gain * attenuation, -pan)


chords = [(50, 57, 64), (46, 53, 60), (53, 60, 67), (48, 55, 62)]
melodies = [
    [(0, 74), (1.5, 69), (3.25, 67)],
    [(1, 65), (2.75, 69)],
    [(0.5, 72), (2, 74), (3.5, 77)],
    [(0, 74), (2.5, 69)],
    [(1, 67), (3, 65)],
    [(0.75, 69), (2.25, 72)],
    [(0, 77), (1.75, 74)],
    [(1, 72), (3, 69)],
]
for bar in range(32):
    start = bar * 4 * BEAT
    chord = chords[(bar // 2) % 4]
    t = np.arange(round(6 * BEAT * RATE)) / RATE
    duration = len(t) / RATE
    envelope = np.minimum(t / 1.25, 1) * np.minimum((duration - t) / 2.2, 1)
    for voice, midi in enumerate(chord):
        phase = .37 * voice
        tone = (.78 * np.sin(2 * np.pi * hz(midi) * t + phase)
                + .16 * np.sin(2 * np.pi * hz(midi) * 2.001 * t + phase)
                + .06 * np.sin(2 * np.pi * hz(midi) * .5 * t + phase))
        tone *= envelope * (.9 + .1 * np.sin(2 * np.pi * .19 * t))
        place(tone, start, .055, (voice - 1) * .42)
    # Alternating phrases leave breathing room between the melody and wildlife.
    if bar % 8 != 7:
        for offset, midi in melodies[bar % 8]:
            pluck(midi + (12 if bar >= 24 and bar % 2 else 0), start + offset * BEAT,
                  .085 if bar < 16 else .07, (-1 if bar % 2 else 1) * .3)
    pluck(chord[0] - 12, start + .08, .095, -.08)
    if bar % 4 != 3:
        for offset in [0, 2.5]:
            t = np.arange(round(.65 * RATE)) / RATE
            drum = np.sin(2 * np.pi * (64 * t + 13 * (1 - np.exp(-t * 18))))
            drum *= (1 - np.exp(-t * 180)) * np.exp(-t * 11)
            place(drum, start + offset * BEAT, .065, .12)
        if bar >= 8:
            for offset in [1.5, 3.5]:
                t = np.arange(round(.18 * RATE)) / RATE
                noise = rng.normal(0, .3, len(t))
                noise = noise - np.convolve(noise, np.ones(9) / 9, mode="same")
                place(noise * np.sin(np.pi * t / .18) ** 2, start + offset * BEAT, .022, -.38)

peak = float(np.max(np.abs(mix)))
mix *= .62 / max(.62, peak)
pcm = np.round(mix * 32767).astype("<i2")
destination = ROOT / "assets" / "savanna-dawn.ogg"
with tempfile.TemporaryDirectory(prefix="savanna-score-") as temporary:
    wav = Path(temporary) / "score.wav"
    with wave.open(str(wav), "wb") as audio:
        audio.setnchannels(2)
        audio.setsampwidth(2)
        audio.setframerate(RATE)
        audio.writeframes(pcm.tobytes())
    subprocess.run(["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-i", str(wav),
                    "-c:a", "vorbis", "-strict", "-2", "-q:a", "4",
                    "-metadata", "title=Dawn over Sungrass",
                    "-metadata", "artist=Savanna Pride", str(destination)], check=True)
print(json.dumps({"path": str(destination), "duration_seconds": LENGTH, "sample_rate": RATE,
                  "channels": 2, "peak": float(np.max(np.abs(mix))),
                  "rms": float(np.sqrt(np.mean(mix * mix))), "bars": 32, "bpm": 72}, indent=2))
