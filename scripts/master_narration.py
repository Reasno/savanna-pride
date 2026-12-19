#!/usr/bin/env python3
"""Master bilingual narration clips to a consistent speech loudness and peak ceiling."""

import json
import math
import pathlib
import struct
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
NARRATION = ROOT / "assets" / "audio" / "narration"
BASELINE_PATH = NARRATION / "duration-baseline-pre-master.json"
TARGET_INTEGRATED_LUFS = -18.0
TARGET_TRUE_PEAK_DBTP = -1.0
LIMITER_LINEAR_LEVEL = 0.564
TARGET_SAMPLE_RATE = 22050
TARGET_CHANNELS = 1
MAX_DURATION_DRIFT_SEC = 0.10


def decode_pcm(path: pathlib.Path) -> tuple[bytes, int]:
    result = subprocess.run(
        [
            "ffmpeg",
            "-hide_banner",
            "-loglevel",
            "error",
            "-i",
            str(path),
            "-f",
            "s16le",
            "-ac",
            str(TARGET_CHANNELS),
            "-ar",
            str(TARGET_SAMPLE_RATE),
            "-",
        ],
        capture_output=True,
        check=True,
    )
    samples = len(result.stdout) // 2
    return result.stdout, samples


def pcm_metrics(pcm: bytes, sample_count: int) -> tuple[float, float]:
    values = struct.unpack("<" + "h" * sample_count, pcm[: 2 * sample_count])
    peak = max(abs(value) for value in values) / 32768
    rms = math.sqrt(sum(value * value for value in values) / sample_count) / 32768
    peak_db = 20 * math.log10(peak) if peak > 0 else -999.0
    rms_db = 20 * math.log10(rms) if rms > 0 else -999.0
    return peak_db, rms_db


def probe(path: pathlib.Path) -> dict:
    result = subprocess.run(
        [
            "ffprobe",
            "-v",
            "error",
            "-show_entries",
            "stream=codec_name,channels,sample_rate:format=duration",
            "-of",
            "json",
            str(path),
        ],
        capture_output=True,
        text=True,
        check=True,
    )
    data = json.loads(result.stdout)
    stream = data["streams"][0]
    return {
        "codec": stream["codec_name"],
        "channels": int(stream["channels"]),
        "sample_rate": int(stream["sample_rate"]),
        "duration": float(data["format"]["duration"]),
    }


def master(source: pathlib.Path, destination: pathlib.Path) -> None:
    subprocess.check_call(
        [
            "ffmpeg",
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-i",
            str(source),
            "-af",
            (
                f"loudnorm=I={TARGET_INTEGRATED_LUFS}:TP={TARGET_TRUE_PEAK_DBTP}:LRA=11,"
                f"alimiter=limit={LIMITER_LINEAR_LEVEL}:level=false"
            ),
            "-ar",
            str(TARGET_SAMPLE_RATE),
            "-ac",
            str(TARGET_CHANNELS),
            "-c:a",
            "libvorbis",
            "-q:a",
            "2",
            str(destination),
        ]
    )


def main() -> int:
    files = sorted(NARRATION.glob("*.ogg"))
    if not files:
        print("No narration OGG files found.", file=sys.stderr)
        return 1

    metrics = []
    failures = []
    duration_drifts = []
    baseline = json.loads(BASELINE_PATH.read_text())

    for source in files:
        temporary = source.with_suffix(".master.tmp.ogg")
        master(source, temporary)
        temporary.replace(source)

        probe_info = probe(source)
        pcm, sample_count = decode_pcm(source)
        peak_db, rms_db = pcm_metrics(pcm, sample_count)
        metrics.append(
            {
                "file": source.name,
                "channels": probe_info["channels"],
                "sample_rate": probe_info["sample_rate"],
                "duration": probe_info["duration"],
                "peak_db": round(peak_db, 2),
                "rms_db": round(rms_db, 2),
            }
        )

        baseline_duration = baseline[source.name]
        duration_drift = abs(probe_info["duration"] - baseline_duration)
        duration_drifts.append(duration_drift)

        if probe_info["codec"] != "vorbis":
            failures.append(f"{source.name}: expected Vorbis, got {probe_info['codec']}")
        if probe_info["channels"] != TARGET_CHANNELS:
            failures.append(f"{source.name}: expected mono, got {probe_info['channels']}")
        if probe_info["sample_rate"] != TARGET_SAMPLE_RATE:
            failures.append(f"{source.name}: expected 22050 Hz, got {probe_info['sample_rate']}")
        if peak_db > TARGET_TRUE_PEAK_DBTP:
            failures.append(f"{source.name}: peak {peak_db:.2f} dBTP exceeds ceiling")
        if duration_drift > MAX_DURATION_DRIFT_SEC:
            failures.append(
                f"{source.name}: duration drifted {duration_drift:.3f} s "
                f"beyond {MAX_DURATION_DRIFT_SEC:.2f} s"
            )

    peaks = [item["peak_db"] for item in metrics]
    rms_values = [item["rms_db"] for item in metrics]
    report = {
        "files": len(metrics),
        "target_integrated_lufs": TARGET_INTEGRATED_LUFS,
        "target_true_peak_dbtp": TARGET_TRUE_PEAK_DBTP,
        "peak_db": {
            "min": round(min(peaks), 2),
            "median": round(sorted(peaks)[len(peaks) // 2], 2),
            "max": round(max(peaks), 2),
        },
        "rms_db": {
            "min": round(min(rms_values), 2),
            "median": round(sorted(rms_values)[len(rms_values) // 2], 2),
            "max": round(max(rms_values), 2),
        },
        "max_duration_drift_sec": round(max(duration_drifts), 3),
        "failures": failures,
    }
    print(json.dumps(report, indent=2, ensure_ascii=False))
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(main())
