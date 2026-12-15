#!/usr/bin/env python3
"""Build an OFL-compliant CJK font subset for all current UI strings."""
import shutil
import sys
from pathlib import Path
from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

root = Path(__file__).resolve().parents[1]
source = Path(sys.argv[1])
out = root / "assets"
out.mkdir(exist_ok=True)
font = instantiateVariableFont(TTFont(source / "NotoSansSC.ttf"), {"wght": 550}, inplace=True)
text = "".join(p.read_text() for p in (root / "src").rglob("*.rs"))
text += "".join((root / p).read_text() for p in ("SCREENPLAY.zh.md", "SCREENPLAY.en.md", "build.rs"))
chars = set(chr(c) for c in range(32, 127)) | set("·×—") | {c for c in text if ord(c) >= 0x2e80}
missing = sorted(chars - {chr(c) for c in font.getBestCmap()})
if missing:
    raise SystemExit(f"Missing glyphs: {''.join(missing)}")
options = subset.Options()
options.name_IDs = ["*"]
sub = subset.Subsetter(options=options)
sub.populate(text="".join(sorted(chars)))
sub.subset(font)
for record in font["name"].names:
    replacement = {1: "Savanna UI Han", 2: "Regular", 3: "Savanna UI Han Regular 1.0",
                   4: "Savanna UI Han Regular", 6: "SavannaUIHan-Regular",
                   16: "Savanna UI Han", 17: "Regular"}.get(record.nameID)
    if replacement:
        record.string = replacement.encode(record.getEncoding())
font.save(out / "savanna-han.ttf")
for name, target in [("BarlowCondensed-Bold.ttf", "barlow-condensed.ttf"),
                     ("Barlow-OFL.txt", "Barlow-OFL.txt"), ("Noto-OFL.txt", "Noto-OFL.txt")]:
    if (source / name).is_file():
        shutil.copyfile(source / name, out / target)
print(f"Subset includes {len(chars)} glyphs.")
