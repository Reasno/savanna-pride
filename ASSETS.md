# Asset provenance

Savanna Pride uses stylized 3D animals, environments, UI and audio.
No artwork, model, animation, music, level or source code from Tiger Simulator
3D is included.

| Material | Production and source | Notice |
| --- | --- | --- |
| Cover illustration | Generated for this project with TRAE GenerateImage; `assets/art/savanna-cover.jpg` | Project LICENSE; generation record below |
| Lion icon | Generated for this project with TRAE GenerateImage; `assets/art/lion-icon.jpg` | Project LICENSE; generation record below |
| Earth material | Generated for this project with TRAE GenerateImage; `assets/art/earth-texture.jpg` | Project LICENSE; generation record below |
| Facial pigmentation | Original generated painting in `assets/art/lion-anatomy-reference.jpg`. Eyelid, bridge and whisker-pad pigmentation is fitted to the modeled feline skull and blended into the fur. | Project LICENSE |
| Fifteen screenplay illustrations | Generated with `GenerateImage` for the corresponding chapters of `SCREENPLAY.zh.md`. Full 2560×1440 originals in `assets/screenplay/generated/`; runtime 1280×720 PNGs in `assets/screenplay/`. Chapter mapping, source dimensions and SHA-256 hashes in `assets/screenplay/generated/manifest.json`. | Project LICENSE |
| West slope investigation | Two paintings generated with `GenerateImage`, depicting the protagonist and two lionesses discovering an elephant or giraffe carcass. Runtime `west-slope-elephant.png` and `6.png` follow the saved hunt choice. Sources, sizes and SHA-256 hashes are recorded in `assets/screenplay/generated/manifest.json`. | Project LICENSE |
| Instinct branch illustrations | `scripts/instinct-art.py` crops the painted-rock illustration into `bereaved-reunion.png` and copies the camp summit ending to `bereaved-home.png`. | Project LICENSE |
| Territory boundary illustrations | West slope rest and Splitrock spring route-choice paintings generated with `GenerateImage` from the game's standing sandstone marker, acacia shade, small spring, bank stones and ochre slopes. Runtime files: `assets/screenplay/west-boundary.png` and `thorn-boundary.png`; originals: `generated/west-boundary-ground.jpg` and `generated/water-choice.jpg`. Sources and SHA-256 hashes are recorded in `assets/screenplay/generated/manifest.json`. | Project LICENSE |
| Seasonal pools and lakebed | Blender water surfaces and the eastern lakebed authored from the collision terrain grid by `scripts/savanna_water.py`, with 0.12 m and 0.10 m rainy-season rise. The eastern pool is dry from chapter 11 until the ending; Splitrock retains water. | Project LICENSE |
| Art exports | PNG runtime textures; cover lettering, resized icon and cartridge pattern from `scripts/store-art.py` | Project LICENSE |
| Animals and scenery | Blender meshes, UVs, armatures and keyed actions in `assets/blender/savanna.blend`. `scripts/quadrupeds.py` and `scripts/savanna_flora.py` author the wildlife and vegetation; `scripts/quadruped_motion.py` bakes the action keys. | Project LICENSE |
| Drinking actions | Original keyed actions for lion, lioness, cub, gazelle, zebra, warthog and buffalo in the Blender source scene, authored with `scripts/quadruped_motion.py`: lowered neck and muzzle, flexed support limbs and small sipping movements. | Project LICENSE |
| Camp | Original Blender granite kopje authored by `scripts/savanna_camp.py`: an uneven summit and continuous flank with changing width, a broad skirt blending into the soil, weathered faces, broken fissures and mineral flecks, acacia shade, dry grass beds and an open meeting ground. Rock support triangles, rendered surfaces and camera heights share the game geometry. Landscape references are recorded in `references/camp.md`. | Project LICENSE |
| Camp rock texture | Generated with `GenerateImage`: `assets/models/camp-rock-generated.jpg`, weathered warm grey sandstone with mineral layers and cracks. `scripts/model-textures.py` prepares a padded 976×976 luminance material in the dedicated half of the 2048×1024 shared atlas; Blender projects it over the camp summit and flanks. Source hash and production record: `assets/models/textures.json`. | Project LICENSE |
| Male lion and ridge king | Blender surface reconstructed and simplified from the [Grab3D Lion](https://grab3d.com/models/animals/lion/) light sculpt. The game mesh has its own fitting, vertex colors, skin weights and authored motion. Grab3D reports an AI-assisted source. | Source CC0 1.0; `licenses/Grab3D-Lion-CC0.txt` in the game packages |
| Surface atlas | Generated for this project with TRAE GenerateImage, `assets/art/blender-material-atlas.jpg`; `scripts/model-textures.py` crops padded material swatches into `assets/models/materials.png`. Actual tool provenance and hashes: `assets/models/textures.json` | Project LICENSE |
| Rival den floors | Original terrain-fitted Blender overlays authored by `scripts/savanna_dens.py`: golden meadow, mossy river stone and fissured sandstone. UVs use the grass and stone swatches of the shared surface atlas. | Project LICENSE |
| Giraffe, elephant and remains | Blender meshes with textured surfaces, skeletal actions and species-specific bone meshes, included in the same source scene and export | Project LICENSE |
| Lion model previews | Captures of the actual game geometry through `web/model-test.mjs`; presentation sheets combine these captures without repainting the model | Project LICENSE |
| Music | Four stereo loops for exploration, the main menu, combat and the finale: “风过金草地”, “金合欢树下”, “山脊屏息” and “征服旷野”. Instrumental tracks generated with the Haimian Music Agent (SeedMusic 1.0), then loop-mastered with equal-power crossfades, loudness matched to about -17 LUFS and encoded as OGG Vorbis; `assets/audio/score.json` records each cue. | Project LICENSE |
| Action sound effects | Synthesized action cues in `src/audio.rs` and `src/combat_sound.rs` | Project LICENSE |
| Lion vocalizations | eardeer's field recording [“Lion roars 1.wav”](https://freesound.org/people/eardeer/sounds/458903/), recorded at Ukutula Game Reserve. Three excerpts were trimmed, filtered, level adjusted, faded and converted to mono PCM for the attack and territory calls. | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |
| Screenshots | Captured directly from the current WebAssembly game renderer using `web/playtest.mjs` | Project LICENSE |
| Barlow Condensed | Jeremy Tribby, [Barlow](https://github.com/jpt/barlow); bundled font | SIL OFL 1.1, `assets/Barlow-OFL.txt` |
| Savanna Han | Subset of [Noto Sans CJK](https://github.com/notofonts/noto-cjk), generated by `scripts/fonts.py` | SIL OFL 1.1, `assets/Noto-OFL.txt` |

`assets/art/generation.json` records image provenance, dates,
dimensions and SHA-256 hashes. The project license
applies to the extent of rights held in each original work; third-party fonts
and dependencies retain their own licenses.

Rust dependencies are locked in Cargo.lock. Every package includes notices
collected from the actual dependency source trees, Rust and its target
toolchain. The game links Gizlet Runtime 1's raylib on Gizlet OS and embeds
raylib in the browser build.
