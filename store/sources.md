# Listing sources

| Export | Source | Reproduction |
| --- | --- | --- |
| `cover.jpg` | `assets/art/savanna-cover.jpg` and Barlow Condensed | `python3 scripts/store-art.py` |
| `icon.png` | `assets/art/lion-icon.jpg` | `python3 scripts/store-art.py` |
| `pattern.png` | Original repeating acacia motif | `python3 scripts/store-art.py` |
| `screenshots/*.png` | Current game renderer; 1024×768, English | `scripts/dev.sh test-web --screenshots` |

The listing screenshot scenes are `water`, `pride`, `ridge`, `journal` and `den`.
The capture setup is defined in `src/main.rs` and `Game::showcase`; capture
mode leaves player saves untouched. `web/playtest.mjs` records the canvas
inside the sandboxed player at the required dimensions. Set
`SAVANNA_TEST_OUTPUT` to the desired capture directory.

AI-image prompts, generator, dimensions and source SHA-256 values are in
`assets/art/generation.json`. Asset attribution and notices are in `ASSETS.md`.
