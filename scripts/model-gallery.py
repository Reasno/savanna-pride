#!/usr/bin/env python3
"""Assemble unretouched in-game model and animation captures."""
import argparse
import shutil
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

parser = argparse.ArgumentParser()
parser.add_argument("--models", type=Path, required=True)
parser.add_argument("--stability", type=Path, required=True)
parser.add_argument("--wildlife", type=Path, required=True)
parser.add_argument("--game", type=Path)
parser.add_argument("--gaits", type=Path)
args = parser.parse_args()
root = Path(__file__).resolve().parents[1]
output = root / "previews/blender"
output.mkdir(parents=True, exist_ok=True)
font = ImageFont.truetype(str(root / "assets/barlow-condensed.ttf"), 22)

def sheet(items, filename, columns=3):
    width, height = 480, 390
    rows = (len(items)+columns-1)//columns
    canvas = Image.new("RGB", (width*columns, height*rows), "#e6e5db")
    draw = ImageDraw.Draw(canvas)
    for i, (path, title) in enumerate(items):
        image = Image.open(path).convert("RGB")
        image.thumbnail((width, height-30), Image.Resampling.LANCZOS)
        x, y = i%columns*width, i//columns*height
        canvas.paste(image, (x+(width-image.width)//2,y))
        draw.text((x+14,y+height-29), title, font=font, fill="#363f2d")
    canvas.save(output/filename, optimize=True)

sheet([(args.models/f"{name}.png", label) for name,label in (
    ("three-quarter","Lion"),("side","Side"),("rear","Rear"),
    ("face","Face"),("lioness","Lioness"),("rival","Ridge king"),
    ("stalk","Stalk"),("pounce","Bite"),("jump-12","Jump"),
)], "lion-model-sheet.png")
sheet([(args.models/"three-quarter.png","Lion"),(args.models/"lioness.png","Lioness")]
      + [(args.stability/f"animal-{name}.png",name.title())
         for name in ("gazelle","zebra","warthog","buffalo","hyena")]
      + [(args.wildlife/f"animal-{name}.png",name.title()) for name in ("giraffe","elephant")],
      "animals.png")
for motion in ("walk","run"):
    images = [Image.open(args.stability/f"stride-{motion}-{i}.png").convert("RGB") for i in range(24)]
    images[0].save(output/f"lion-{motion}.gif", save_all=True, append_images=images[1:],
                   duration=42, loop=0)
images = [Image.open(args.models/f"jump-{i}.png").convert("RGB").resize((640,480))
          for i in range(30)]
images[0].save(output/"lion-jump.gif", save_all=True, append_images=images[1:],
               duration=33, loop=0)
for name in ("three-quarter","three-quarter-640","rear","lioness","face"):
    shutil.copyfile(args.models/f"{name}.png", output/f"game-{name}.png")
if args.gaits:
    names=("gazelle","zebra","warthog","buffalo","hyena","giraffe","elephant")
    tiles=Image.new("RGB",(1000,7*164),"#e6e5db")
    labels=ImageDraw.Draw(tiles)
    for row,name in enumerate(names):
        for col,step in enumerate((0,5,10,15,20)):
            im=Image.open(args.gaits/f"animal-{name}-run-{step}.png").convert("RGB")
            im.thumbnail((200,150),Image.Resampling.LANCZOS)
            tiles.paste(im,(col*200,row*164+14))
        labels.text((8,row*164-2),name.title(),font=font.font_variant(size=14),fill="#363f2d")
    tiles.save(output/"wildlife-strides.png")
if args.game:
    for name in ("water","pride","ridge","journal","den"):
        shutil.copyfile(args.game/f"{name}.png", root/f"store/screenshots/{name}.png")
    sheet([(args.game/f"{name}-zh-640.png",label) for name,label in (
        ("water","Waterhole"),("spring","Spring"),("foothill","Foothill"),
        ("combat-melee","Combat"),("encounter-rescue","Rescue"),("den-assignment","Pride duties"),
    )],"gameplay.png")
print(output)
