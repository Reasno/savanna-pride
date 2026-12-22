#!/usr/bin/env python3
"""Prepare mip-safe material swatches from the generated surface atlas."""
import hashlib
import json
import numpy as np
from pathlib import Path
from PIL import Image, ImageEnhance, ImageFilter, ImageStat, ImageOps
from material_atlas import SIZE, LIONS, WILDLIFE, LIONESS
from prey_atlas import PREY, PREY_MARGIN
from animal_palette import grade

root = Path(__file__).resolve().parents[1]
source = root/"assets/art/blender-material-atlas.jpg"
pigment_source = root/"assets/art/lion-anatomy-reference.jpg"
image = Image.open(source).convert("RGB")
cell = image.width // 4
atlas = Image.new("RGB", (1024, 1024), "white")
skull_profile=np.asarray(json.loads((root/"assets/models/skull-profile.json").read_text()))
for index in range(16):
    x, y = index % 4 * cell, index // 4 * cell
    box = (x+16, y+16, x+cell-16, y+cell-16)
    if index == 3:
        box = (x+28, y+20, x+cell-28, y+155)
    if index == 4:
        # Use only the flank stripe patch; the generated eye is outside it.
        box = (x+295, y+30, x+445, y+325)
    tile = image.crop(box).resize((232,232),Image.Resampling.LANCZOS)
    if index == 8:
        stone_source = root/"assets/art/golden-stone.jpg"
        stone = Image.open(stone_source).convert("RGB")
        tile = stone.crop((30,30,stone.width-30,stone.height-30)).resize((232,232), Image.Resampling.LANCZOS)
    tile = tile.convert("L").filter(ImageFilter.GaussianBlur(.65))
    # Vertex paint supplies albedo hue. The atlas supplies material detail.
    mean = ImageStat.Stat(tile).mean[0]
    if index < 4:
        # Feline fur and facial islands retain their sculpted material detail.
        strength = .70 if index==1 else .48 if index==0 else .55 if index==2 else .34
        brightness = 222
    else:
        strength = .93 if index==8 else .72 if index in (4,5,7) else .27
        brightness = 238
        # Wide matte strokes hold up to the oblique handheld camera.
        tile = tile.filter(ImageFilter.GaussianBlur(.55 if index in (4,5,7) else 1.35))
    tile = tile.point(lambda v:max(20,min(255, int(brightness+(v-mean)*strength)))).convert("RGB")
    if index == 3:
        # Repaint a symmetric frontal fur field around the landmarks of the
        # actual sculpture. The mane and background never enter this island.
        art=np.asarray(Image.open(pigment_source).convert("RGB").crop((755,125,1215,595)))
        y,x=np.mgrid[0:232,0:232]/231
        x=(x-.5)*1.0; y=.49-y*.90
        sy=np.interp(y,[-.41,-.32,-.235,-.17,-.08,.00,.119,.23,.36,.49],
                        [421,396,347,313,285,253,164,125,84,50])
        xc=np.interp(y,[-.41,-.10,.119,.49],[253,253,243,242])
        sx=xc+x*np.interp(y,[-.41,-.23,-.04,.119,.49],[306,333,354,320,334])
        def sample(x,y):
            x=np.clip(x,0,art.shape[1]-2); y=np.clip(y,0,art.shape[0]-2)
            j=x.astype(int); i=y.astype(int); a=(x-j)[...,None]; b=(y-i)[...,None]
            return ((1-b)*((1-a)*art[i,j]+a*art[i,j+1])+b*((1-a)*art[i+1,j]+a*art[i+1,j+1]))
        pigment=sample(sx,sy)
        # The cub's frontal pigment keeps its landmarks with gentler broad
        # forehead bands. Adult felines use their dedicated color islands.
        forehead = np.clip((y-.16)/.20,0,1)
        pigment += (np.array([204,155,99])-pigment)*forehead[...,None]*.10
        base=(np.asarray(tile)[:,:,:1]/222)*np.array([204,155,99])
        # Skull silhouettes merge into the surrounding short fur.
        falloff=np.clip((.415-np.abs(x))/.106,0,1)*np.clip((.44-y)/.115,0,1)
        falloff*=np.clip((y+.40)/.052,0,1)
        falloff=falloff**2*(3-2*falloff)
        pigment=pigment*.90+np.array([13,10,7])
        tile=Image.fromarray(np.uint8(np.clip(base+(pigment-base)*falloff[...,None],0,255)))
        # The skull has a separate continuous cylindrical island; the orbital
        # details and muzzle use the frontal island. Both sample the same
        # landmarks, then the skull paint fades into short fur at the nape.
        yy,xx=np.mgrid[0:232,0:232]/231
        j=(1-yy)*(len(skull_profile)-1)
        z,cy,rx,ry=[np.interp(j,np.arange(len(skull_profile)),skull_profile[:,k]) for k in range(4)]
        px=rx*np.sin(np.pi*xx); py=cy+ry*np.cos(np.pi*xx)
        iy=np.uint8(np.clip((.49-py)/.90*231,0,231))
        ix=np.uint8(np.clip((.5+px)*231,0,231))
        frontal=np.asarray(tile)[iy,ix]
        short=np.asarray(atlas.crop((12,12,244,244)))[:,:,:1]/255
        ground=short*np.array([211,157,92])
        mask=np.clip((z+.015)/.34,0,1)
        mask=(mask**2*(3-2*mask))[...,None]
        skin=Image.fromarray(np.uint8(np.clip(ground+(frontal-ground)*mask,0,255)))
        atlas.paste(Image.fromarray(np.pad(np.asarray(skin),((12,12),(12,12),(0,0)),mode="edge")),(512,0))
    if index in (4,5):
        tile = ImageOps.autocontrast(tile, cutoff=3)
        tile = tile.point(lambda v: 28+int(v*.89) if index==4 else 78+int(v*.69))
        repeat_x,repeat_y = (3,1) if index==4 else (3,4)
        repeated = Image.new("RGB",(232*repeat_x,232*repeat_y))
        for ry in range(repeat_y):
            for rx in range(repeat_x):
                repeated.paste(tile,(rx*232,ry*232))
        tile = repeated.resize((232,232),Image.Resampling.LANCZOS)
    tile_x, tile_y = index%4*256, index//4*256
    # Twelve-pixel edge extrusion protects islands through mip level four.
    atlas.paste(tile, (tile_x+12,tile_y+12))
    atlas.paste(tile.crop((0,0,1,232)).resize((12,232)),(tile_x,tile_y+12))
    atlas.paste(tile.crop((231,0,232,232)).resize((12,232)),(tile_x+244,tile_y+12))
    strip = atlas.crop((tile_x,tile_y+12,tile_x+256,tile_y+13))
    atlas.paste(strip.resize((256,12)),(tile_x,tile_y))
    strip = atlas.crop((tile_x,tile_y+243,tile_x+256,tile_y+244))
    atlas.paste(strip.resize((256,12)),(tile_x,tile_y+244))
# A white texel island allows colored facial details and gameplay effects
# to share this texture and draw pass without sampling a surface swatch.
atlas.paste((255,255,255),(0,0,10,10))
out = root/"assets/models/materials.png"
camp_source = root/"assets/models/camp-rock-generated.jpg"
camp = Image.open(camp_source).convert("RGB").resize((976,976),Image.Resampling.LANCZOS)
# Vertex colors supply the rock's warm pigment; retain broad mineral variation.
camp = camp.convert("L").filter(ImageFilter.GaussianBlur(2.1))
mean = ImageStat.Stat(camp).mean[0]
camp = camp.point(lambda v:max(152,min(255,int(236+(v-mean)*.49)))).convert("RGB")
wide = Image.new("RGB",(2048,1024),"white")
wide.paste(atlas,(0,0))
wide.paste(Image.fromarray(np.pad(np.asarray(camp),((24,24),(24,24),(0,0)),mode="edge")),(1024,0))
wide.save(root/"assets/models/surfaces.png", optimize=True)
atlas = Image.new("RGB", (SIZE, SIZE), "white")
atlas.paste(wide, (0, 0))
lion_sources = []
for name, (x, y, width, height) in LIONS.items():
    path = root/"assets/models/lions"/f"{name}.png"
    tile = grade(name, Image.open(path).convert("RGB"))
    assert tile.size == (width, height), (name, tile.size)
    if width < 2048:
        # Face and eye islands reach the UV boundary; extrude for mip filtering.
        atlas.paste(Image.fromarray(np.pad(np.asarray(tile),
                    ((16, 16), (16, 16), (0, 0)), mode="edge")), (x-16, y-16))
    else:
        atlas.paste(tile, (x, y))
    lion_sources.append({
        "source": str(path.relative_to(root)),
        "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
        "rect": [x, y, width, height],
    })
wildlife_sources = []
for name, (x, y, width, height) in WILDLIFE.items():
    path = root/"assets/models/wildlife"/f"{name}.png"
    tile = grade(name, Image.open(path).convert("RGB").resize((width, height), Image.Resampling.LANCZOS))
    atlas.paste(Image.fromarray(np.pad(np.asarray(tile),
                ((16, 16), (16, 16), (0, 0)), mode="edge")), (x-16, y-16))
    wildlife_sources.append({
        "source": str(path.relative_to(root)),
        "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
        "rect": [x, y, width, height],
    })
lioness_sources = []
for name, (x, y, width, height) in LIONESS.items():
    path = root/"assets/models/lioness"/f"{name}.png"
    tile = grade(name, Image.open(path).convert("RGB"))
    assert tile.size == (width, height), (name, tile.size)
    atlas.paste(Image.fromarray(np.pad(np.asarray(tile),
                ((16, 16), (16, 16), (0, 0)), mode="edge")), (x-16, y-16))
    lioness_sources.append({
        "source": str(path.relative_to(root)),
        "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
        "rect": [x, y, width, height],
    })
prey_sources = []
for name, (x, y, width, height) in PREY.items():
    path = root/"assets/models/prey"/f"{name}.png"
    tile = grade(name, Image.open(path).convert("RGB"))
    assert tile.size == (width, height), (name, tile.size)
    pad = PREY_MARGIN
    atlas.paste(Image.fromarray(np.pad(np.asarray(tile),
                ((pad, pad), (pad, pad), (0, 0)), mode="edge")), (x-pad, y-pad))
    prey_sources.append({
        "source": str(path.relative_to(root)),
        "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
        "rect": [x, y, width, height],
    })
    if name == "elephant":
        hide = root/"assets/art/elephant-hide-generated.jpg"
        prey_sources[-1].update({
            "hide_source": str(hide.relative_to(root)),
            "hide_source_sha256": hashlib.sha256(hide.read_bytes()).hexdigest(),
            "production": "GenerateImage elephant hide; filtered and projected by body region onto the authored UV map",
        })
atlas.save(out,optimize=True)
record = {
    "source":"assets/art/blender-material-atlas.jpg",
    "production":"TRAE GenerateImage; cropped material swatches, neutral luminance detail, padded atlas",
    "source_sha256":hashlib.sha256(source.read_bytes()).hexdigest(),
    "face_pigment_source":"assets/art/lion-anatomy-reference.jpg",
    "face_pigment_sha256":hashlib.sha256(pigment_source.read_bytes()).hexdigest(),
    "texture":"assets/models/materials.png",
    "sandstone_source":str(stone_source.relative_to(root)),
    "sandstone_sha256":hashlib.sha256(stone_source.read_bytes()).hexdigest(),
    "texture_sha256":hashlib.sha256(out.read_bytes()).hexdigest(),
    "animal_palette": {
        "script": "scripts/animal_palette.py",
        "sha256": hashlib.sha256((root/"scripts/animal_palette.py").read_bytes()).hexdigest(),
        "production": "Species-specific broad pigment grading with unfiltered fine-detail residual; luminance masks preserve markings",
    },
    "camp_rock_source":str(camp_source.relative_to(root)),
    "camp_rock_production":"GenerateImage; warm weathered sandstone, neutral luminance, padded dedicated material",
    "camp_rock_source_sha256":hashlib.sha256(camp_source.read_bytes()).hexdigest(),
    "lion_textures": lion_sources,
    "wildlife_textures": wildlife_sources,
    "lioness_textures": lioness_sources,
    "lioness_sources": [
        {"source": str(path.relative_to(root)), "sha256": hashlib.sha256(path.read_bytes()).hexdigest()}
        for path in (root/"assets/art/lioness-face-generated.jpg", root/"assets/art/lioness-coat-generated.jpg")
    ],
    "lioness_production": "GenerateImage frontal face and side coat; anatomical projection and pigment baked into existing UVs",
    "prey_textures": prey_sources,
    "prey_swatch_source": "assets/art/prey-coat-swatches.jpg",
    "prey_swatch_sha256": hashlib.sha256((root/"assets/art/prey-coat-swatches.jpg").read_bytes()).hexdigest(),
    "prey_production": "GenerateImage swatches; crop, grade and project to the prey mesh UVs",
    "lion_face_source": "assets/art/lion-face-generated.jpg",
    "lion_face_source_sha256": hashlib.sha256((root/"assets/art/lion-face-generated.jpg").read_bytes()).hexdigest(),
    "lion_face_production": "GenerateImage from the supplied reference's visible facial features; aligned and baked to the facial UV island",
    "size":[SIZE,SIZE],
}
(root/"assets/models/textures.json").write_text(json.dumps(record,indent=2)+"\n")
print(out)
