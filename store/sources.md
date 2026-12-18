# Listing sources

| Export | Source | Reproduction |
| --- | --- | --- |
| `cover.jpg` | Golden Wilderness title painting and Barlow Condensed | `python3 scripts/store-art.py` |
| `icon.png` | Portrait crop of the male lion in `assets/art/golden-wilderness-cover.jpg` | `python3 scripts/store-art.py` |
| `pattern.png` | Original repeating acacia motif | `python3 scripts/store-art.py` |
| Listed screenshots | Current game renderer; 1024×768, Simplified Chinese | `node web/store-screenshots.mjs` |

The gallery shows the lion and a companion in the plains, Pearl Shallows,
a giraffe on the range, a melee warning, an illustrated story page and the
hunter assignment menu. The grassland portrait and giraffe use the game's
HUD toggle. Run from the project root with `SAVANNA_WEB_ROOT` set to the
extracted browser package. The script captures the canvas without retouching.

AI-image prompts, generator, dimensions and source SHA-256 values are in
`assets/art/generation.json`. Asset attribution and notices are in `ASSETS.md`.
