#!/usr/bin/env python3
"""Measure exported paw heights and assemble unretouched browser jump captures."""
import argparse
import json
import struct
import subprocess
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]


def decode(data):
    offset = 0

    def take(size):
        nonlocal offset
        result = data[offset:offset + size]
        assert len(result) == size, "Truncated model archive"
        offset += size
        return result

    def unpack(fmt):
        return struct.unpack(fmt, take(struct.calcsize(fmt)))

    def string():
        return take(unpack("<H")[0]).decode()

    assert take(4) == b"SPM3"
    models = {}
    for _ in range(unpack("<H")[0]):
        name, bones = string(), unpack("<B")[0]
        meshes = []
        for _ in range(3):
            vertices, indices = unpack("<II")
            meshes.append((take(vertices * 44), take(indices * 4)))
        clips = {}
        for _ in range(unpack("<B")[0]):
            clip = string()
            frames, loop = unpack("<HB")
            clips[clip] = (frames, loop, take(frames * bones * 48))
        models[name] = (bones, meshes, clips)
    assert offset == len(data)
    return models


def paw_heights(model, clip, t):
    bones, meshes, clips = model
    frames, _, data = clips[clip]
    frame = max(0, min(1, t)) * (frames - 1)
    a, b = int(frame), min(int(frame) + 1, frames - 1)
    weight = frame - a
    palettes = [struct.unpack_from("<" + "f" * bones * 12, data, i * bones * 48)
                for i in (a, b)]
    matrices = [x + (y - x) * weight for x, y in zip(*palettes)]
    feet = {True: [], False: []}
    for vertex in struct.iter_unpack("<8f12B", meshes[0][0]):
        x, y, z = vertex[:3]
        if y >= .16 or abs(x) <= .1:
            continue
        height = 0
        for bone, mass in zip(vertex[12:16], vertex[16:20]):
            index = bone * 12 + 4
            m = matrices[index:index + 4]
            height += (m[0] * x + m[1] * y + m[2] * z + m[3]) * mass / 255
        feet[z > 0].append(height)
    assert all(feet.values()), "Missing paw vertices"
    front, hind = min(feet[True]), min(feet[False])
    return {"front_m": front, "hind_m": hind, "hind_minus_front_m": hind - front}


def gallery(before, after):
    indices = (2, 4, 8, 13, 19, 22, 23, 25)
    font = ImageFont.truetype(str(ROOT / "assets/barlow-condensed.ttf"), 24)
    for directory, name in ((before, "before"), (after, "after")):
        canvas = Image.new("RGB", (1920, 780), "#e3e3d7")
        draw = ImageDraw.Draw(canvas)
        for cell, index in enumerate(indices):
            image = Image.open(directory / f"jump-{index}.png").convert("RGB")
            image = image.resize((480, 360), Image.Resampling.LANCZOS)
            x, y = cell % 4 * 480, cell // 4 * 390
            canvas.paste(image, (x, y))
            draw.text((x + 12, y + 362), f"{index / 30:.3f} s", font=font, fill="#30392c")
        canvas.save(ROOT / "previews" / f"lion-jump-{name}.png")
        images = [Image.open(directory / f"jump-{i}.png").convert("RGB").resize((640, 480))
                  for i in range(30)]
        images[0].save(ROOT / "previews" / f"lion-jump-{name}.gif", save_all=True,
                       append_images=images[1:], duration=33, loop=0)
        if name == "after":
            images[0].save(ROOT / "previews/lion-jump-slow.gif", save_all=True,
                           append_images=images[1:], duration=132, loop=0)
    comparison = Image.new("RGB", (1920, 780), "#e3e3d7")
    draw = ImageDraw.Draw(comparison)
    for row, (directory, label) in enumerate(((before, "Before"), (after, "After"))):
        for column, index in enumerate((4, 19, 23, 25)):
            image = Image.open(directory / f"jump-{index}.png").convert("RGB")
            image = image.resize((480, 360), Image.Resampling.LANCZOS)
            x, y = column * 480, row * 390
            comparison.paste(image, (x, y))
            draw.text((x + 12, y + 362), f"{label} · {index / 30:.3f} s",
                      font=font, fill="#30392c")
    comparison.save(ROOT / "previews/lion-jump-comparison.png")


def reference_gallery():
    """Keep the landing contact detail alongside the complete generated sequence."""
    source = ROOT / "previews/jump-reference"
    paths = sorted(source.glob("*.jpg"))
    assert len(paths) == 8, "Expected eight generated key poses"
    canvas = Image.new("RGB", (1920, 1080), "#f8f6ee")
    draw = ImageDraw.Draw(canvas)
    font = ImageFont.truetype(str(ROOT / "assets/barlow-condensed.ttf"), 24)
    labels = ("Approach", "Compression", "Takeoff", "Ascent",
              "Gather", "Descent", "Front-paw contact", "Recovery")
    for index, (path, label) in enumerate(zip(paths, labels)):
        image = Image.open(path).convert("RGB")
        image.thumbnail((480, 500), Image.Resampling.LANCZOS)
        x, y = index % 4 * 480, index // 4 * 540
        canvas.paste(image, (x + (480 - image.width) // 2, y + (500 - image.height) // 2))
        draw.text((x + 14, y + 507), f"{index + 1}. {label}", font=font, fill="#3b392d")
    canvas.save(ROOT / "previews/lion-jump-keyframes.jpg", quality=95)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--baseline", default="v1.3.3")
    parser.add_argument("--before", type=Path)
    parser.add_argument("--after", type=Path)
    args = parser.parse_args()
    old = decode(subprocess.check_output(
        ["git", "show", f"{args.baseline}:assets/models/savanna.spm"], cwd=ROOT))
    new = decode((ROOT / "assets/models/savanna.spm").read_bytes())
    assert old.keys() == new.keys()
    changed = {}
    for name in old:
        assert old[name][:2] == new[name][:2], f"Geometry changed: {name}"
        assert old[name][2].keys() == new[name][2].keys()
        clips = [clip for clip in old[name][2] if old[name][2][clip] != new[name][2][clip]]
        if clips:
            changed[name] = clips
    samples = []
    for clip, t in (("prepare", 1), ("air", .18), ("air", .5), ("air", .85),
                    ("land", 0), ("land", .25), ("land", .56), ("land", 1)):
        samples.append({"clip": clip, "phase": t,
                        "before": paw_heights(old["lion"], clip, t),
                        "after": paw_heights(new["lion"], clip, t)})
    # Inspect the whole action, including times between baked frames.
    for name in ("lion", "lion_king"):
        for clip in ("prepare", "air", "land"):
            for frame in range(121):
                t = frame / 120
                heights = paw_heights(new[name], clip, t)
                lift = 4 * .8704 * t * (1 - t) if clip == "air" else 0
                assert min(heights["front_m"], heights["hind_m"]) + lift > -.03, (
                    f"{name} {clip} {t}: paw penetrates the ground")
    report = {"units": "metres", "geometry_unchanged": True, "changed_clips": changed,
              "ground_clearance_samples": 726, "paw_samples": samples}
    output = ROOT / "previews" / "lion-jump-measurements.json"
    output.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2))
    if args.before and args.after:
        gallery(args.before, args.after)
    if (ROOT / "previews/jump-reference").exists():
        reference_gallery()


if __name__ == "__main__":
    main()
