#!/usr/bin/env python3
"""Convert reviewed AI illustrations into deterministic runtime resources."""
import hashlib
import json
from pathlib import Path
from PIL import Image, ImageOps

root = Path(__file__).resolve().parents[1]
assets = root / "assets"
for source, target, size in [
    ("savanna-cover.jpg", "cover.png", (1280, 720)),
    ("earth-texture.jpg", "terrain.png", (512, 512)),
]:
    image = Image.open(assets / "art" / source).convert("RGB")
    image.resize(size, Image.Resampling.LANCZOS).save(assets / target, optimize=True)
records = json.loads((assets / "art/generation.json").read_text())
for stem, purpose in [
    ("cg-dry-river", "Opening: fresh tracks in the dried riverbed"),
    ("cg-two-tracks", "First territory: Sena points toward the reed bank"),
    ("cg-spring-cubs", "The guarded spring and the cubs behind it"),
    ("cg-homeward", "Finale: the young lion leads the way home"),
]:
    source = assets / "art" / f"{stem}.jpg"
    with Image.open(source) as image:
        image.convert("RGB").resize((1024, 576), Image.Resampling.LANCZOS).save(
            assets / f"{stem}.png", optimize=True)
    if not any(item["file"] == source.name for item in records["assets"]):
        records["assets"].append({"file": source.name, "purpose": purpose,
                                  "generated_on": "2026-12-13", "generator": "TRAE GenerateImage"})
quartet = assets / "art" / "cg-story-quartet.jpg"
with Image.open(quartet) as image:
    if image.size != (2560, 1440):
        raise ValueError("The four-scene art source must be 2560×1440.")
    # The thin dividers in the source sit at x=1280 and y=736.
    for stem, bounds in [
        ("cg-sena", (0, 0, 1276, 732)),
        ("cg-rescue", (1284, 0, 2560, 732)),
        ("cg-return-hunt", (0, 740, 1276, 1440)),
        ("cg-ridge-king", (1284, 740, 2560, 1440)),
    ]:
        frame = ImageOps.fit(image.crop(bounds), (1024, 576), Image.Resampling.LANCZOS)
        frame.save(assets / f"{stem}.png", optimize=True)
if not any(item["file"] == quartet.name for item in records["assets"]):
    records["assets"].append({
        "file": quartet.name,
        "purpose": "Four storyboard illustrations: meeting Sena, rescuing the cub, Nara's return and the ridge king",
        "generated_on": "2026-12-13",
        "generator": "TRAE GenerateImage",
    })
for item in records["assets"]:
    path = assets / "art" / item["file"]
    item["sha256"] = hashlib.sha256(path.read_bytes()).hexdigest()
    item["size"] = list(Image.open(path).size)
(assets / "art/generation.json").write_text(json.dumps(records, ensure_ascii=False, indent=2) + "\n")
print("Prepared cover, terrain and chapter CGs; recorded source checksums.")
