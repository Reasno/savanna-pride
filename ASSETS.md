# Asset provenance

Savanna Pride uses stylized 3D animals, environments, UI and audio.
No artwork, model, animation, music, level or source code from Tiger Simulator
3D is included.

| Material | Production and source | Notice |
| --- | --- | --- |
| Main menu | Low-poly lion family painting from `assets/art/savanna-cover.jpg`, exported by `scripts/prepare-art.py`. | Project LICENSE |
| Cover | Golden Wilderness painting for in-game backgrounds and the store cover; store lettering and export via `scripts/store-art.py`. | Project LICENSE |
| Icon | Original stylized lion portrait `assets/art/lion-icon.jpg`, generated with GenerateImage and resized by `scripts/store-art.py`. | Project LICENSE |
| Earth and sky | GenerateImage paintings `assets/art/golden-wilderness-soil.jpg` and `golden-wilderness-sky.jpg`. Soil is baked to a neutral 512-pixel brush texture. The mirrored 2048×512 sky strip follows the camera heading. | Project LICENSE |
| Facial pigmentation | Original generated painting in `assets/art/lion-anatomy-reference.jpg`. Eyelid, bridge and whisker-pad pigmentation is fitted to the modeled feline skull and blended into the fur. | Project LICENSE |
| Fifteen illustrated story scenes | Original Golden Wilderness paintings produced with GenerateImage. `scripts/golden-story.py` exports the 1280×720 illustrations from single paintings and framed sheets. Source files, crops and hashes are in `assets/screenplay/generated/manifest.json`. | Project LICENSE |
| West slope investigation | Two distinct paintings show the giraffe or elephant remains according to the saved hunt choice. | Project LICENSE |
| Instinct branch illustrations | `scripts/instinct-art.py` crops the painted-rock illustration into `bereaved-reunion.png` and copies the camp summit ending to `bereaved-home.png`. | Project LICENSE |
| Territory boundary illustrations | The west slope stone stands in acacia shade; at Splitrock the protagonist faces three gaunt lionesses. Both Golden Wilderness paintings are listed in the screenplay manifest. | Project LICENSE |
| Seasonal pools and lakebed | Blender water surfaces and the eastern lakebed are authored from the collision terrain grid by `scripts/savanna_water.py`. The water fades into the bank based on local depth at the current seasonal level. The eastern pool is dry from chapter 11 until the ending; Splitrock retains water and has a low grassy approach from the west-slope route. | Project LICENSE |
| Art exports | PNG runtime textures; cover lettering, resized icon and cartridge pattern from `scripts/store-art.py` | Project LICENSE |
| HUD symbols | Original vector status icons in `assets/hud.svg`, exported to `assets/hud.png` by `scripts/hud-art.py`. | Project LICENSE |
| Animals and scenery | Blender meshes, UVs, armatures and keyed actions in `assets/blender/savanna.blend`. `scripts/golden_meshes.py` bakes foliage, stone pigments and acacia ground shadows. `scripts/quadruped_motion.py` authors the actions. | Project LICENSE |
| Six prey species | Gazelle, zebra, warthog, Cape buffalo, giraffe and African elephant. `scripts/rebuild-prey.py` builds the forms and fits 26 bones from the [front and side studies](references/prey-lowpoly/README.md). The GenerateImage coat and skin swatches in `assets/art/prey-coat-swatches.jpg` are graded and baked into the animal UVs by `scripts/bake-prey-coats.py`. Each mesh has three detail levels. | Project LICENSE |
| Adult spotted hyena | Original Blender mesh modeled from GenerateImage front and side studies. A generated short-fur pattern and region-specific pigmentation are baked to `assets/models/wildlife/hyena.png`. The model has 2,960 / 1,716 / 888 triangles, 26 fitted bones and eight keyed actions. | Project LICENSE |
| Adult lioness | Original Blender sculpt based on the generated clay profile in `references/lioness-clay.jpg`. GenerateImage face and coat sources in `assets/art/lioness-{face,coat}-generated.jpg` are fitted to the eye, muzzle, coat and ear surfaces and baked into the two color maps in `assets/models/lioness/`. The mesh has 26 bones, nine keyed actions and 8,810 / 4,668 / 2,378 triangles across its three detail levels. | Project LICENSE |
| Drinking actions | Original keyed actions for lion, lioness, cub, gazelle, zebra, warthog and buffalo in the Blender source scene, authored with `scripts/quadruped_motion.py`: lowered neck and muzzle, flexed support limbs and small sipping movements. | Project LICENSE |
| Lion jump and dodge actions | Original in-place Blender actions authored with `scripts/lion_motion.py` and `scripts/quadruped_motion.py`. Motion references `references/motion/lion-jump.mp4` and `lion-dodge.mp4` were generated with GenerateVideo. The game controls trajectory, collision and timing; the clips control body compression, paw placement, tail and mane. | Project LICENSE |
| Camp | Original Blender granite kopje authored by `scripts/savanna_camp.py`: an uneven summit and continuous flank with changing width, a broad skirt blending into the soil, weathered faces, broken fissures and mineral flecks, acacia shade, dry grass beds and an open meeting ground. Rock support triangles, rendered surfaces and camera heights share the game geometry. Landscape references are recorded in `references/camp.md`. | Project LICENSE |
| Camp rock texture | Generated with `GenerateImage`: `assets/models/camp-rock-generated.jpg`, weathered warm grey sandstone with mineral layers and cracks. `scripts/model-textures.py` prepares a padded 976×976 luminance material; Blender projects it over the camp summit and flanks. Source hash and production record: `assets/models/textures.json`. | Project LICENSE |
| Male lion and ridge king | Suncrest geometry reconstructed and simplified from the [Grab3D Lion](https://grab3d.com/models/animals/lion/) light sculpt, with a symmetric chin, four-weight skinning, 30 bones and authored motion including four mane controls. The protagonist and king each have 9,780 / 4,596 / 2,200 triangles across three detail levels and separate coat textures. Grab3D reports an AI-assisted source. | Source CC0 1.0; `licenses/Grab3D-Lion-CC0.txt` in the game packages |
| Protagonist face | `assets/art/lion-face-generated.jpg` was generated with GenerateImage from a description of the supplied reference's visible facial features. Eye, nose, muzzle and chin landmarks were aligned and baked into `assets/models/lions/hero-face.png`. The king uses the Suncrest painted coat. | Project LICENSE |
| Surface atlas | Generated fur and surface paintings, including `assets/art/blender-material-atlas.jpg` and `assets/art/golden-stone.jpg`, plus the lion color textures in `assets/models/lions/`. `scripts/model-textures.py` assembles the 4096×4096 shared color atlas. Blender retains source UVs and normal maps; the game uses atlas color and animated vertex lighting. Provenance and hashes: `assets/models/textures.json`. | Project LICENSE |
| Animal color grading | `scripts/animal_palette.py` grades broad coat pigmentation during atlas assembly and preserves the unfiltered fine-detail residual. Species masks control dark mane and buffalo tones, lioness mottling, elephant skin and ears, hyena ground color and the light pigments of striped or spotted prey. Cub fur and forehead pigment are graded in `scripts/model-textures.py`. Source color maps retain their painted detail and dimensions. | Project LICENSE |
| Rival den floors | Original terrain-fitted Blender overlays authored by `scripts/savanna_dens.py`: golden meadow, mossy river stone and fissured sandstone. UVs use the grass and stone swatches of the shared surface atlas. | Project LICENSE |
| Giraffe, elephant and remains | Blender meshes with textured surfaces, skeletal actions and species-specific bone meshes, included in the same source scene and export | Project LICENSE |
| Lion model previews | Captures of the actual game geometry through `web/model-test.mjs`; presentation sheets combine these captures without repainting the model | Project LICENSE |
| Music | Four stereo loops for exploration, the main menu, combat and the finale: “风过金草地”, “金合欢树下”, “山脊屏息” and “征服旷野”. Instrumental tracks generated with the Haimian Music Agent (SeedMusic 1.0), then loop-mastered with equal-power crossfades, loudness matched to about -17 LUFS and encoded as OGG Vorbis; `assets/audio/score.json` records each cue. | Project LICENSE |
| Action sound effects | Synthesized action cues in `src/audio.rs` and `src/combat_sound.rs` | Project LICENSE |
| Story narration | 142 bilingual scene-page clips, including 22 branch-route variants, generated with text-to-speech in a calm, mature male documentary voice. Clips are mono 22.050 kHz Vorbis OGG; `assets/audio/narration/manifest.json` records scene, page, route variant and language. `scripts/master_narration.py` applies loudnorm targeting -18 LUFS and a peak limiter; the audited decoded PCM peaks range from -4.53 to -2.19 dB, RMS from -21.19 to -17.84 dB, and duration drift versus the pre-master baseline is at most 0.024 s. | AI-generated narration; included under the project distribution terms |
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
