# Savanna Pride 1.1.2 development validation

This development build includes the 24-chapter campaign, both water
choices, pride assignments, encounters, and rare wildlife. It runs on
Gizlet OS ARM64 and in the Gizlet browser player.

| Area | Evidence |
| --- | --- |
| Simulation and assets | 120 checks pass, covering unrestricted region access, chapter-controlled story actors, early spring drinking with source-specific mission progress, saved landscape stages, campaign progression, narrative memories, pact warnings and endings, landmark notes, Tavi's growth, raid defense and bounded food loss, combat, food accounting, saves, navigation, and a 25,000-frame mixed-input run. Field checks cover both pact guides walking the real trail, waiting and saving, water recovery resuming without repeating gifts, and Sena reaching the outlet from the claim with full or depleted health. |
| Native checks | 13 checks pass for camera obstacles, dialogue and story replay, save and exit, process termination saves, audio decoding, water flow facing upward on the terrain, and rendering animals and their remains. Dialogue reading freezes the world and preserves camera direction, and returns to Play or Journal. |
| Narrative browser checks | [23 checks pass](previews/narrative-browser-checks.json) in Chinese and English: speaker-labelled subtitles, camp conversation, line advancement, simulation pause, return view, journal replay and save reload. The [subtitle](previews/narrative-subtitle-zh.png), [conversation](previews/narrative-dialogue-zh.png) and [journal](previews/narrative-journal-zh.png) captures show the interface at 640×480. |
| Landscape browser checks | [25 checks pass](previews/landscape-browser-checks.json) in Chromium 159.0.8154.6: all-region access, absence of future mission actors, saved landscape stages, matching cameras, early spring drinking without skipping the Jade task, Chinese and English starting maps, and WebGL submission. The [starting map](previews/landscape-open-map-zh.png) and [water comparison](previews/landscape-recovery.png) render at 640×480. [Pixel checks](previews/landscape-pixel-checks.json) confirm visible changes in the water and bank regions. |
| Field performance browser checks | [23 checks pass](previews/field-scene-browser-checks.json): clearing, rising water, finished recovery, pause and save reload, shared and separate guides walking ahead and waiting, distinct memories, protected performers and WebGL submission. The [clearing](previews/field-spring-clearing.png), [flowing outlet](previews/field-spring-flowing.png), [Ash scout](previews/field-guide-shared.png) and [Tavi](previews/field-guide-separate.png) captures render at 640×480. |
| Browser regression | [380 checks and scenarios pass](previews/camp-browser-checks.json) in Chromium 159.0.8154.6, including 214 controller checks, illustrated stories, companion hunts, narrative, landscapes, music, field performances, save lifecycle, rendering and 18 natural-camp checks. |
| Campaign | A fresh controller journey completes all 24 chapters on shared water without a defeat or reload. Separate and shared choices each reach the second spring claim and reconcile their food gifts. The deterministic simulation reaches the finale on both choices. The [finale](previews/camp-story-ending.png) records the completed controller journey. |
| Blender source | `assets/blender/savanna.blend` contains 111 named meshes. Ten animated animals have 26 bones, eight actions and three detail levels each. The lion has 10,028 / 4,611 / 2,205 triangles. Re-export from Blender 5.3.1 reproduces `assets/models/savanna.spm` and its manifest byte for byte. |
| Modeling and motion | [58 browser model and animation views](previews/field-scene-model-checks.json) render without errors. The lion's continuous head, mane and torso use the CC0 Grab3D sculpt as a source; `references/open-models/README.zh.md` records the modeling references for species and plants. `previews/blender/` contains gray and textured renders, in-game animals, and walk, gallop and jump captures. All ten animated animals pass Blender stance travel and height checks for walk, run and stalk. |
| Large wildlife | Four browser controller trials cover giraffes and elephants, each solo and with a hunting companion. Players can damage either animal; companions help in group hunts. |
| Package audits | Local build `1.1.2-dev.21`: the ARM64 lite package contains 98 files; the WebAssembly full package contains 102. Both embed the current natural camp and match the verified build outputs. They pass file allowlist, internal checksum, executable format, asset embedding and host-path and credential scans. `dist/SHA256SUMS.txt` records the archive hashes. |
| Store configuration | Zero project checker errors and warnings. The packages are local development builds. |
| Water choice at 640×480 | The [field view](previews/open-map-water-choice.png) and [map](previews/open-map-water-atlas.png) show both choices and the east trail. |
| R36S | The ARM64 package passed inspection. This build has no on-device gameplay or frame-rate result. |

## Rendering configuration

Terrain, rocks, water and vegetation use immutable indexed buffers. An
opaque mesh pass shares camera and material state. Animated animals keep
their index and texture coordinate buffers in graphics memory; the game
skins each visible mesh and streams its positions and lighting colors in
one upload through four rotating buffers. Effects use separate streams.
Gizlet OS uses 24 buffers for the 2D batch and requests 4× MSAA.
The handheld configuration is 640×480, balanced quality, with a 32 FPS
loop cap.

All regions are accessible at the beginning; the physical outer perimeter
and scenery collision remain active. Story actors appear with their task
chapters. After the southern claim, Sena walks to the spring outlet. With
the player and Sena nearby, the 18-second performance clears sediment,
reveals descending surface flow, raises the pools and restores shore color.
Pause and save reload preserve its progress; continuing north finishes
the optional performance. The shader changes water elevation and local
ground color without rebuilding the terrain. Securing water supply remains
a campaign and pride-management action.

Shared water provides an Ash scout on the northern hoofprint trail;
separate water provides Tavi. Both walk along navigable ground, wait for a
nearby player and remain outside the king's battle. Their actions unlock
distinct memories. Field performers do not belong to the damageable
animal collection. Speaking Sena and Tavi turn toward the player; the
existing escort and companion combat rules continue to operate.

The device comparisons follow
[Gizlet's raylib performance method](https://gizlet.io/blog/agent-raylib-performance):
the same device, camera motion, model detail, quality and frame cap, with
90 warmup frames and 360 timed frames in each trial. Frame percentiles
include submission and presentation waits; they do not measure panel scanout.

## Reproduce the checks

### Scene music

Four original stereo cues share a D-Dorian theme. Exploration uses flute,
plucked strings and restrained skin drums; camp uses warm wooden tines;
story scenes use sparse flute and strings; combat uses low drums and strings.
The cues run for 98.46, 87.27, 96.00 and 71.11 seconds respectively, at
32 kHz. Scene changes use linear fades; pause menus lower the music.
Music stops on focus loss or when disabled. Combat holds its scene through
four seconds of alert gaps, and dialogue takes priority over combat.

The final Ogg files decode with raylib's Vorbis decoder.
[Decoded audio checks](previews/music/audio-checks.json) show peaks stay
below 0.714, exact durations match the authored loops, and the boundary
sample steps stay below the normal 99.9th-percentile adjacent sample steps.
Mono retains more than 99% of the stereo RMS level. The native suite has
13 passing checks, including score decoding, combat hold and narrative priority.
[Fifteen browser music checks](previews/music/browser-checks.json) pass
for stream loading, camp, exploration, dialogue, combat, pause, focus and
the music setting. Web Audio output contains nonzero PCM while music plays
and silent PCM when music is disabled.
[Sixty-two controller checks](previews/music/controller-checks.json) pass
in standalone and hosted players, covering movement direction, analog speed,
camera rotation, pause, journal and story replay.

The [96-second audition](previews/music/savanna-suite.mp3) presents
exploration, camp, story and combat in that order. The local ARM64 lite and
WebAssembly full development packages embed the current models and all four scores.
They pass archive, checksum, executable-format, host-path and credential checks.
R36S listening and frame-rate checks have not been performed
for this soundtrack.

```sh
python3 scripts/compose.py
./scripts/dev.sh test-model
node web/music-test.mjs
./scripts/dev.sh test-web --probe-controls
```

### Camp model

The camp comprises a weathered granite kopje, an acacia shade canopy, three dry
grass beds and an open meeting ground. The irregular summit rises about
five metres above camp; a broad sloping flank connects it to the ground.
Support triangles, shelter footprints and canopy volumes supply both
the Blender model and the body/camera checks.
The camp model contains 2,444 triangles and uses the existing
material atlas and static mesh pass.
Broken surface fissures and irregular mineral flecks conform to the
walkable rock surface and give the slope a coarse weathered appearance.

The current workspace passes 120 logic checks and 13 native checks. The
asset check covers the open meeting ground, upward-facing soil, terrain
clearance, summit elevation, mesh-to-support triangle agreement, ascent,
descent and cliff-edge support.

Nine 640×480 browser scenes, including distant, ramp and summit views,
pass rendering and WebGL checks. Nine controller checks cover walking up
the ramp, standing and looking around on the summit, jumping and landing,
following the ramp back to ground and remaining unharmed.
Screens: [camp views](previews/blender/camp-sheet.png).
Evidence: [rock controller checks](previews/blender/camp-climb-controls.json).
Camp frame rate and physical screen appearance have not been measured
on R36S for this build.

```sh
./scripts/dev.sh test
./scripts/dev.sh test-model
./scripts/dev.sh web
./scripts/dev.sh test-web
./scripts/dev.sh model-views
./scripts/dev.sh model-views --stability
./scripts/dev.sh model-views --wildlife
node web/rare-wildlife-test.mjs
./scripts/dev.sh package aarch64-unknown-linux-gnu wasm32-unknown-emscripten
```

Run the installed game with `--benchmark water 360`, then repeat with
`ridge` and `pride`. Compare the default to `SAVANNA_ACTOR_STREAM=0` with
the order reversed in the second trial. For a matching frame from either
mode, run `--capture <scene> <output.png> --zh`. Benchmarks and captures
use fixed showcase scenes and do not write the player's save.
