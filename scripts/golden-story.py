"""Export reviewed story compositions with the chapter identities in the manifest."""
import hashlib
import json
import os
from pathlib import Path
from PIL import Image, ImageOps
import runpy

root = Path(__file__).resolve().parents[1]
art, story = root/"assets/art", root/"assets/screenplay"
manifest = story/"generated/manifest.json"
entries = [e for e in json.loads(manifest.read_text()) if "derived_from" not in e]
# Insets exclude the hand-painted sheets' irregular central rules.
sheets = {
    "dawn": (("0","1","2",None), (2048,1152)),
    "territory": (("4","west-boundary",None,"5"), (2032,1176)),
    "spring": ((None,"west-slope-elephant",None,None), (2030,1166)),
    "ridge": (("10","splitrock-standoff","12","14"), (2048,1152)),
}
individual = {"3":"nara-ravine", "6":"golden-west-giraffe", "11":"golden-drinking-five-lions",
              "7":"golden-reunion", "thorn-boundary":"golden-thorn-choice"}
sha = lambda path: hashlib.sha256(path.read_bytes()).hexdigest()
boxes = {}
for sheet,(names,(mx,my)) in sheets.items():
    for i,name in enumerate(names):
        if name is None:
            continue
        source = art/f"golden-chapters-{sheet}.jpg"
        with Image.open(source) as image:
            w,h=image.size
            box=(mx+32 if i%2 else 30, my+35 if i//2 else 29,
                 w-30 if i%2 else mx-35,h-30 if i//2 else my-35)
        boxes[name]=(source,box)

for entry in entries:
    name=Path(entry["runtime"]).stem
    if name in individual:
        source=art/(individual[name]+".jpg")
        image=Image.open(source).convert("RGB")
        box=(0,0,*image.size)
        image=image.resize((1280,720),Image.Resampling.LANCZOS)
        method="GenerateImage; full painting"
    else:
        source,box=boxes[name]
        image=ImageOps.fit(Image.open(source).crop(box), (1280,720), method=Image.Resampling.LANCZOS)
        method="GenerateImage; framed sheet panel"
    output=story/entry["runtime"]
    image.save(output,optimize=True)
    entry.update(source=Path(os.path.relpath(source,story)).as_posix(),
                 source_dimensions=list(Image.open(source).size),crop_box=list(box),
                 sha256=sha(output),source_sha256=sha(source),method=method)
runpy.run_path(str(root/"scripts/instinct-art.py"))
for source,name,box in [("4.png","bereaved-reunion.png",(0,120,976,669)),
                        ("14.png","bereaved-home.png",(0,0,1280,720))]:
    main=next(e for e in entries if e["runtime"]==source)
    entries.append(dict(scene=main["scene"],chapter=main["chapter"],name=main["name"]+" · 幼狮死亡分支",
        derived_from=source,source=source,runtime=name,method="Crop of chapter painting" if name.startswith("bereaved-reunion") else "Same chapter painting",
        source_dimensions=[1280,720],runtime_dimensions=[1280,720],crop_box=list(box),
        source_sha256=sha(story/source),sha256=sha(story/name)))
manifest.write_text(json.dumps(entries,ensure_ascii=False,indent=2)+"\n")
