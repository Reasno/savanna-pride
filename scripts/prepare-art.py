#!/usr/bin/env python3
"""Convert reviewed AI illustrations into deterministic runtime resources."""
import hashlib
import json
from pathlib import Path
from PIL import Image

root = Path(__file__).resolve().parents[1]
assets = root / "assets"
for source, target, size in [
    ("savanna-cover.jpg", "cover.png", (1280, 720)),
    ("earth-texture.jpg", "terrain.png", (512, 512)),
]:
    image = Image.open(assets / "art" / source).convert("RGB")
    image.resize(size, Image.Resampling.LANCZOS).save(assets / target, optimize=True)
records = json.loads((assets / "art/generation.json").read_text())
for item in records["assets"]:
    path = assets / "art" / item["file"]
    item["sha256"] = hashlib.sha256(path.read_bytes()).hexdigest()
    item["size"] = list(Image.open(path).size)
(assets / "art/generation.json").write_text(json.dumps(records, ensure_ascii=False, indent=2) + "\n")
print("Prepared cover and terrain; recorded source checksums.")
