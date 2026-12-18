#!/usr/bin/env python3
"""Export listing art from the reviewed project sources."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

root = Path(__file__).resolve().parents[1]
store = root / "store"
store.mkdir(exist_ok=True)
painting = Image.open(root / "assets/art/golden-wilderness-cover.jpg").convert("RGB")
cover = painting.resize((1920, 1080), Image.Resampling.LANCZOS)
overlay = Image.new("RGBA", cover.size)
draw = ImageDraw.Draw(overlay)
for x in range(1100):
    draw.line((x, 0, x, 1080), fill=(12, 36, 34, int(155 * (1 - x / 1100))))
cover = Image.alpha_composite(cover.convert("RGBA"), overlay)
draw = ImageDraw.Draw(cover)
font_path = str(root / "assets/barlow-condensed.ttf")
large = ImageFont.truetype(font_path, 158)
small = ImageFont.truetype(font_path, 34)
draw.text((96, 292), "SAVANNA", fill="#fff1c9", font=large, stroke_width=1)
draw.text((96, 445), "PRIDE", fill="#fff1c9", font=large, stroke_width=1)
draw.line((102, 655, 358, 655), fill="#e7ad58", width=5)
draw.text((102, 693), "A HOME IN THE WILD", fill="#e9d6ae", font=small)
cover.convert("RGB").save(store / "cover.jpg", quality=94, subsampling=0)
Image.open(root / "assets/art/lion-icon.jpg").convert("RGB").resize((512, 512), Image.Resampling.LANCZOS).save(store / "icon.png", optimize=True)
pattern = Image.new("RGBA", (512, 512))
draw = ImageDraw.Draw(pattern)
for y in range(-40, 560, 128):
    for x in range(-40, 560, 128):
        dx = x + (64 if (y + 40) // 128 % 2 else 0)
        draw.arc((dx, y, dx + 48, y + 32), 195, 345, fill=(240, 216, 157, 25), width=2)
        draw.line((dx + 24, y + 26, dx + 24, y + 62), fill=(240, 216, 157, 25), width=2)
pattern.save(store / "pattern.png", optimize=True)
preview = Path("/tmp/savanna-pride-build/art-review")
preview.mkdir(parents=True, exist_ok=True)
cover.convert("RGB").resize((640, 360), Image.Resampling.LANCZOS).save(preview / "cover-640.jpg", quality=95)
Image.open(store / "icon.png").resize((64,64), Image.Resampling.LANCZOS).save(preview / "icon-64.png")
print("Exported store cover, icon and repeating acacia pattern.")
