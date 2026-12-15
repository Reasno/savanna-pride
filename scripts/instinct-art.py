"""Prepare narrative close-ups from the game's generated illustrations."""
from pathlib import Path
from shutil import copyfile
from PIL import Image

root = Path(__file__).resolve().parents[1]
assets = root / "assets/screenplay"
for source, target, box in [
    ("4.png", "bereaved-reunion.png", (0, 120, 976, 669)),
    ("13.png", "own-way.png", (0, 275, 624, 626)),
]:
    with Image.open(assets / source) as image:
        image.crop(box).resize((1280, 720), Image.Resampling.LANCZOS).save(assets / target)

copyfile(assets / "14.png", assets / "bereaved-home.png")
