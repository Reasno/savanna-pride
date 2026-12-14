# Savanna Pride 1.1.0 validation

This release includes the 24-chapter campaign, both water
choices, pride assignments, encounters, and rare wildlife. It runs on
Gizlet OS ARM64 and in the Gizlet browser player.

| Area | Evidence |
| --- | --- |
| Simulation and assets | 102 checks pass, covering campaign progression, combat, food accounting, saves, navigation, and a 25,000-frame mixed-input run. Asset checks cover finite bone poses, three detail levels, skin deformation through every lion action, planted feet, landing compression, and terrain and boundary alignment. |
| Native checks | Eight checks pass for camera obstacles, story replay, save and exit, process termination saves, and rendering animals and their remains. |
| Browser gameplay | 275 checks pass in Chromium 159.0.8154.6 with the packaged WebAssembly and browser entry files. The controller run reaches chapter 24 with zero defeats, beats the ridge king using dodges and counters, and returns to the den after the finale. The suite also covers both water choices, analog movement and looking, hunting and food returns, save recovery, story replay, hosted input, and WebGL submission. Raw checks: `previews/blender/browser-checks.json`. |
| Blender source | `assets/blender/savanna.blend` contains 111 named meshes. Ten animated animals have 26 bones, eight actions and three detail levels each. The lion has 10,028 / 4,611 / 2,205 triangles. Re-export from Blender 5.3.1 reproduces `assets/models/savanna.spm` and its manifest byte for byte. |
| Modeling and motion | The lion's continuous head, mane and torso use the CC0 Grab3D sculpt as a source; `references/open-models/README.zh.md` records the modeling references for species and plants. `previews/blender/` contains gray and textured renders, in-game animals, and walk, gallop and jump captures. All ten animated animals pass Blender stance travel and height checks for walk, run and stalk. |
| Large wildlife | Four controller trials cover giraffe and elephant encounters, both solo and with hunters. Players can damage either animal, receive damage when alone and get damage assistance from companions. |
| Package audits | The ARM64 lite package contains 98 files; the WebAssembly full package contains 102. Both pass file allowlist, internal checksum, executable format, asset embedding and host-path and credential scans. `dist/SHA256SUMS.txt` records the archive hashes. |
| Store configuration | Zero project checker errors and warnings. The Store workflow publishes both targets from the `v1.1.0` tag. |

## Rendering configuration

Terrain, rocks, water and vegetation use immutable indexed buffers. An
opaque mesh pass shares camera and material state. Animated animals keep
their index and texture coordinate buffers in graphics memory; the game
skins each visible mesh and streams its positions and lighting colors in
one upload through four rotating buffers. Effects use separate streams.
Gizlet OS uses 24 buffers for the 2D batch and requests 4× MSAA.
The tested handheld configuration is 640×480, balanced quality, with
a 32 FPS loop cap.

The device comparisons follow
[Gizlet's raylib performance method](https://gizlet.io/blog/agent-raylib-performance):
the same device, camera motion, model detail, quality and frame cap, with
90 warmup frames and 360 timed frames in each trial. Frame percentiles
include submission and presentation waits; they do not measure panel scanout.

## R36S results

Two trials per scene on the 1.1.0 release candidate (`1.1.0-dev.3`) compare the
per-triangle stream and the default animal stream within the same executable,
with the order reversed for the second trial.

| Scene | Loop FPS, per-triangle stream | Loop FPS, default | Frame time p95, per-triangle → default |
| --- | ---: | ---: | ---: |
| Waterhole | 31.71–31.75 | 32.00 | 32.63–32.83 → 31.32–31.35 ms |
| Red Ridge | 28.81–29.42 | 31.99 | 38.66–40.12 → 31.33–31.34 ms |
| Pride camp | 26.13–27.61 | 31.57–31.80 | 41.19–43.87 → 32.56–33.69 ms |

Matched 640×480 frames of the waterhole, ridge, camp and map boundary
have zero differing pixels. Frames and timed runs are in
`previews/blender/r36s/`. The installed executable matches the packaged
ARM64 ELF. Both save files were backed up and had identical SHA-256
hashes before installation and after the game launched from Gizlet.
Physical button feel and screen shimmer require a hands-on check; the
timed route tests rendering with a rotating camera and animated animals.

## Reproduce the checks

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
