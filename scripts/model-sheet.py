#!/usr/bin/env python3
"""Arrange unretouched game-renderer captures into a character contact sheet."""
import argparse
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

parser = argparse.ArgumentParser()
parser.add_argument("captures", type=Path)
parser.add_argument("output", type=Path)
args = parser.parse_args()
root = Path(__file__).resolve().parents[1]
font_path = root / "assets/barlow-condensed.ttf"

def font(size):
    return ImageFont.truetype(str(font_path), size)

canvas = Image.new("RGB", (2080, 1720), "#e6e5dc")
draw = ImageDraw.Draw(canvas)
draw.text((40, 29), "SAVANNA PRIDE", font=font(49), fill="#253a31")
draw.text((41, 90), "MALE LION  /  IN-GAME MODEL", font=font(24), fill="#58685d")
for name, label, x, y in [
    ("three-quarter", "01  THREE-QUARTER", 32, 144),
    ("side", "02  SIDE", 1056, 144),
    ("face", "03  FACE", 32, 916),
    ("rear", "04  REAR", 1056, 916),
]:
    image = Image.open(args.captures / f"{name}.png").convert("RGB")
    image = image.resize((992, 744), Image.Resampling.LANCZOS)
    canvas.paste(image, (x, y))
    draw.rounded_rectangle((x+18,y+17,x+283,y+55),radius=4,fill="#e6e5dc")
    draw.text((x+30,y+20),label,font=font(24),fill="#364a3e")
draw.text((40,1680),"Actual WebAssembly renderer captures  |  Shared model for Gizlet OS and browser",
          font=font(23),fill="#58685d")
args.output.parent.mkdir(parents=True,exist_ok=True)
canvas.save(args.output, optimize=True)
print(args.output)
