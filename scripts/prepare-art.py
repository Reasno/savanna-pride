#!/usr/bin/env python3
"""Convert reviewed AI illustrations into deterministic runtime resources."""
import hashlib
import json
from pathlib import Path
from PIL import Image, ImageOps

root = Path(__file__).resolve().parents[1]
assets = root / "assets"
for source, target, size in [
    ("savanna-cover.jpg", "title-cover.png", (1280, 720)),
    ("golden-wilderness-cover.jpg", "cover.png", (1280, 720)),
    ("golden-wilderness-soil.jpg", "terrain.png", (512, 512)),
    ("golden-wilderness-sky.jpg", "sky.png", (2048, 512)),
]:
    image = Image.open(assets / "art" / source).convert("RGB")
    if target == "terrain.png":
        # Regional vertex paint supplies hue, the tile supplies brush shapes.
        image = ImageOps.colorize(image.convert("L"), (123, 119, 106), (255, 249, 230), blackpoint=105, whitepoint=251)
    if target == "sky.png":
        # A mirrored pair gives exact color continuity at both wrap seams.
        half = image.resize((size[0]//2, size[1]),Image.Resampling.LANCZOS)
        image = Image.new("RGB",size)
        image.paste(half,(0,0))
        image.paste(ImageOps.mirror(half),(half.width,0))
    image.resize(size, Image.Resampling.LANCZOS).save(assets / target, optimize=True)
records = json.loads((assets / "art/generation.json").read_text())
records.pop("generated_on",None)
active = {"golden-wilderness-cover.jpg":"In-game background and store cover",
          "golden-wilderness-soil.jpg":"Brush-painted soil albedo",
          "golden-wilderness-sky.jpg":"Panoramic clouds and distant mesas"}
records["assets"] = [item for item in records["assets"] if item["file"] in {"lion-anatomy-reference.jpg","lion-icon.jpg","savanna-cover.jpg"}]
records["assets"] += [dict(file=k, purpose=v, generator="TRAE GenerateImage", generated_on="2026-12-18") for k,v in active.items()]
for item in records["assets"]:
    path = assets / "art" / item["file"]
    item["sha256"] = hashlib.sha256(path.read_bytes()).hexdigest()
    item["size"] = list(Image.open(path).size)
(assets / "art/generation.json").write_text(json.dumps(records, ensure_ascii=False, indent=2) + "\n")
print("Prepared cover and terrain; recorded source checksums.")
