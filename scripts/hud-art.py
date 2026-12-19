#!/usr/bin/env python3
"""Export the vector status icons to the runtime HUD atlas."""
from pathlib import Path

import cairosvg

ROOT = Path(__file__).resolve().parents[1]
cairosvg.svg2png(url=str(ROOT / "assets/hud.svg"), write_to=str(ROOT / "assets/hud.png"))
print("Exported 216×144 status icon atlas")
