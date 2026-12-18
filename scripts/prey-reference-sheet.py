"""Ground-align the front and side reference and Blender clay renders."""
from pathlib import Path
import sys

from PIL import Image, ImageDraw, ImageFont

REF = Path(__file__).resolve().parents[1]/"references/prey-lowpoly"
CLAY, DEST = map(Path,sys.argv[1:])
ROWS = [
    ("gazelle","瞪羚",(.14,.168,.85,.85),(.26,.132,.74,.857)),
    ("zebra","斑马",(.148,.115,.962,.967),(.215,.091,.77,.966)),
    ("warthog","疣猪",(.059,.071,.951,.916),(.156,.072,.863,.921)),
    ("buffalo","非洲水牛",(.027,.074,.964,.917),(.087,.063,.914,.914)),
    ("giraffe","长颈鹿",(.182,.051,.719,.942),(.347,.05,.616,.939)),
    ("elephant","非洲象",(.026,.243,.935,.866),(.222,.214,.77,.864)),
]
FONT = "/System/Library/Fonts/STHeiti Medium.ttc"
canvas = Image.new("RGB",(1778,1730),"#202522")
draw = ImageDraw.Draw(canvas)


def text(x,y,label,size,color="#f2eee2"):
    draw.text((x,y),label,font=ImageFont.truetype(FONT,size),fill=color)


text(20,12,"六种猎物  /  正侧白模对照",42)
text(22,70,"统一显示高度，比较胸肩、腿长、关节位置和正面宽度。",23,"#c5caba")
for i,label in enumerate(("侧面参考","Blender 正交侧面","正面参考","Blender 正交正面")):
    text(20+437*i,119,label,25)
for row,(name,label,*bounds) in enumerate(ROWS):
    y0 = 153+261*row
    text(21,y0,label,22,"#e3cf9d")
    for i,view in enumerate(("side","front")):
        ref = Image.open(next(REF.glob(f"{name}-{view}.*"))).convert("RGB")
        ref = ref.crop(tuple(round(x*s) for x,s in zip(bounds[i],ref.size*2)))
        new = Image.open(CLAY/f"{name}-{view}.png").convert("RGBA")
        new = new.crop(new.getchannel("A").getbbox())
        height = min(200, int(410/max(ref.width/ref.height,new.width/new.height)))
        for col,image in ((2*i,ref),(2*i+1,new)):
            tile = Image.new("RGB",(425,224),"#7f8583")
            patch = image.resize((round(image.width/image.height*height),height),Image.Resampling.LANCZOS)
            tile.paste(patch,((tile.width-patch.width)//2,213-patch.height),patch if patch.mode=="RGBA" else None)
            canvas.paste(tile,(20+437*col,y0+27))
DEST.parent.mkdir(exist_ok=True,parents=True)
canvas.save(DEST,quality=94,subsampling=0)
