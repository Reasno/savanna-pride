#!/usr/bin/env python3
"""Trim leading silence or a provider opening prefix from narration source audio."""

import argparse
import json
import pathlib
import subprocess
import sys

TARGET_SAMPLE_RATE = 22050
TARGET_CHANNELS = 1


def probe_duration(path: pathlib.Path) -> float:
    result = subprocess.run(
        [
            "ffprobe",
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "json",
            str(path),
        ],
        capture_output=True,
        text=True,
        check=True,
    )
    return float(json.loads(result.stdout)["format"]["duration"])


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=pathlib.Path, help="Source narration WAV file")
    parser.add_argument("destination", type=pathlib.Path, help="Trimmed mono 22.050 kHz WAV output")
    parser.add_argument("--threshold", type=float, default=-45.0, help="Silence threshold in dB")
    parser.add_argument("--min-silence", type=float, default=0.08, help="Leading silence duration to detect, seconds")
    parser.add_argument("--keep-pad", type=float, default=0.03, help="Silence to retain after first speech, seconds")
    args = parser.parse_args()

    if not args.source.is_file():
        print(f"Source file not found: {args.source}", file=sys.stderr)
        return 1

    args.destination.parent.mkdir(parents=True, exist_ok=True)
    before = probe_duration(args.source)
    filter_chain = (
        f"silenceremove=start_periods=1:"
        f"start_threshold={args.threshold}dB:"
        f"start_duration={args.min_silence}:"
        f"start_silence={args.keep_pad}"
    )
    subprocess.check_call(
        [
            "ffmpeg",
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-i",
            str(args.source),
            "-af",
            filter_chain,
            "-ar",
            str(TARGET_SAMPLE_RATE),
            "-ac",
            str(TARGET_CHANNELS),
            str(args.destination),
        ]
    )
    after = probe_duration(args.destination)
    print(
        json.dumps(
            {
                "source": args.source.name,
                "destination": args.destination.name,
                "source_duration": round(before, 6),
                "trimmed_duration": round(after, 6),
                "leading_removed": round(max(before - after, 0.0), 6),
            },
            ensure_ascii=False,
            indent=2,
        )
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
