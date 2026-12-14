# Savanna Pride · 狮群：旷野之心

A third-person 3D savanna adventure for Gizlet OS. Hunt with a lion pride,
raise a rescued cub, secure three territories and confront the ridge king.
The 24-chapter journey has eight illustrated story scenes with four pages each, three upgrade
paths, discoveries and a den to manage.

The original score shares a D-Dorian theme across four scenes: open flute and
plucked strings in the wild, warm wooden tines at camp, sparse flute and
strings during the story, and low skin drums with strings in combat.
Scene changes crossfade over 1.8 seconds. Combat music stays through brief
alert gaps and plays below exploration volume to leave room for attack cues.
Pause menus lower the music; the music setting and loss of focus mute it.
Rebuild the score with `python3 scripts/compose.py` (NumPy, SoundFile and FFmpeg).
An audition of exploration, camp, story and combat is in
`previews/music/savanna-suite.mp3`, with 24 seconds per scene.

## Play

Start at the Sungrass den. Stalk to approach
prey quietly, sprint to close the gap, and pounce when in range. Collect a
catch with X to add it to the pride's shared food. Roar at a territory stone after
clearing nearby threats. Break line of sight with rocks, then step out to
counter. Orange marks show where an enemy is about to strike. The bottom
prompt indicates where the attack is coming from and when to counter.
Fallen animals rest on their side. Once all available food is collected,
the catch becomes a skeleton; a partly collected catch keeps its remaining food.
Completed contested hunts also leave bones at the site.
From the start, giraffes and elephants can appear in open ground
away from camps and story meeting points. Every two minutes of active play,
the world rolls a 12% chance for a giraffe or an 8% chance for an elephant;
each species has at most one animal on the map. These large animals remain
peaceful until injured. Their heavy strikes have a 0.9-second warning,
resist bites and roars, and can quickly defeat a lone lion. Bring hunters
from the Pride page and dodge during the warning. Leaving their patrol
range lets you disengage. A giraffe yields six meals and an elephant eight,
subject to carrying capacity. Replacement animals use the same rare roll.
The circular radar keeps the player in the center and north at the top.
Distant gold and purple objectives stay inside the radar's rim.
The lower-left bronze status frame groups the level badge, health, stamina,
food stock and fullness. Health numbers are displayed inside the health bar.
The outer ridges
follow continuous asymmetric curves shared by terrain, body collision and
camera limits. Atlas terrain colors stay within the same outline.
Every region is accessible from the start. The outer perimeter, rocks and
tree canopies remain physical obstacles.
Wildlife and companions steer around obstacles during ordinary travel.
Blocked routes are replanned within their accessible territory; committed
pounces and charges keep their telegraphed direction.
Lion locomotion uses Blender skeletal actions with planted paws, bent joints,
head motion and tail sway. The jump includes a paw tuck, forward reach and
landing pose. Current model and motion previews are in `previews/blender/`.
Follow the gold exclamation point to your next
story objective. Follow the
worn meadow path around the hyena patrols to drink at Jade Waterhole.
Territory claims secure food and water supply. Important story actors appear
when their chapters begin, so exploration cannot kill them ahead of their tasks.
Purple exclamation points mark active encounters. Sneak past
unaware hyenas with L2 or drive them off to rescue a lioness. Chase
scavengers away from a carcass to collect up to three meals, as space permits.
Press X at the site to finish either encounter. If you leave the site,
its guards turn back. Main objectives use gold.
After meeting Sena, go to the ambush marker. She circles to the far side
of the zebra while you close in with L2. Pounce with A and collect the
meat with X. If it bolts, Sena's interception slows it enough to catch on foot.
At Jade Waterhole, follow the cub's pawprints into the ravine. Hold L2 to
approach and press X as soon as the rescue prompt appears. If the hyenas
spot you, fall back to the water's edge and approach quietly again, or
drive them off.
If you leave an escort behind, the objective points back to the waiting
companion. When herding the zebra, walk to the marker behind it, then
stay a few steps behind it at a walk. Ground arrows and the map mark the bend.
At the ford, the Reed pride attacks in turns. Dodge the lunge and pounce
during recovery. When a guard is badly wounded and close enough, Y can
drive them away. The mission counts each of the three guards and the
territory claim. Walk Nara back to the den for five portions and clues to the spring.
At the slope entrance, look for the ochre markings on the rocks. Follow
the wet stone to Splitrock Spring, an uneven shallow pool bordered by
stone clusters and reeds. Observe the keeper from the bank, then
walk both paths around the spring. At the bank, press X to share the
water in turns and make peace with Ash. On the side trail, press Y to
keep a separate water route. The atlas marks both spots. The separate
route has a guard at the south stone.
At the claim, shared water brings stores up to at least 14 meals and
separate water brings them up to at least 18.
When the journey turns north, follow the hoofprints along the ridge and press
X by the scout to send two meals to the cubs. Continue toward the ridge
king. If you're injured, eat from the pause menu before heading in.
After the fight, meet the young lion at the horizon marker and
follow him past the acacia to the den.

Jade Waterhole and Splitrock Spring begin with shallow water and dry banks.
After the first drink, Jade's water rises and its banks become greener. The
water agreement begins Splitrock's recovery; securing both springs restores
full water levels and green shores. These visual stages follow saved story
progress. Exploring or drinking early does not secure the pride's water supply.

Eat from shared food anywhere via the pause menu, or press X when the
interaction prompt says **Eat**. At the shore, X drinks when stamina is
low and offers an available meal when stamina is full. At camp, X can feed
an immature cub one meal. At zero fullness, the lion automatically eats one shared meal.
Once both springs are connected, the lion can eat early when below 36
fullness outside camp.

When you secure a water route, stationed hunters add food as time
passes. In **Journal → Pride**,
choose a member and preview the daily food balance and raid risk before
assigning a duty. Every recruited hunter can hunt with you when not occupied
by a story mission. You can bring multiple hunters; each follows and attacks,
and an injured hunter returns to recover. Other duties bring food home
or guard the den. A working den guard also gives the cub two growth points
per meal instead of one, at the same food cost. Each hunting route takes one hunter.
The daily estimate includes three meals for the player. Press X on the
Pride page to see today's actual stock changes and yesterday's settlement.
Each occupied enemy outpost adds 10 percentage points to the daily raid
chance. A working den guard cuts the total to one third, rounded up.
During a raid the guard intercepts and attacks the invaders, even while
the player is away. Raiders can injure the guard; a heavily injured or unfed guard
cannot fight. After combat the guard returns to its post. Defense resumes
after loading a save, and the result settles without the player returning.
Drive off raiders before they steal up to two meals. At zero food,
assigned duties pause until you collect food. The Pride page highlights the
empty food reserve and marks paused assignments. Sena
joins the first zebra ambush even when there is no food in reserve.

To keep a trail safe, find a red outpost on the map and drive off its
guards. Y scatters nearby badly wounded guards. When the site turns
purple, approach the ring and press Y to secure it for your pride.
The site turns green and its guards will not return. Outposts that
remain unmarked can be reoccupied after ten minutes.

Chapter illustrations pause play. Through hunting, raising the cub and
choosing how to share water, the solitary hunter learns to trust the pride.
Sena speaks plainly about risk, Nara expects dependable duties, and the
young lion learns to lead the way home. Each scene shows the next action.
Press A to read on or B to skip; replay any
unlocked scene in **Journal → Journey**.
The Chinese story text is also available in [STORY.zh.md](STORY.zh.md).

Field subtitles name the speaker and follow the drought, the search for
water and the herd's northern passage. Combat warnings take priority.
At camp, X opens a conversation when the prompt says **Talk at camp**;
food collection, feeding and a needed meal take priority. A or X advances
one line, and B closes the conversation. Reading pauses hunger, supplies
and combat, and preserves the camera direction.
In **Journal → Journey**, X switches between illustrated chapters and
**Field memories**. Select a memory with Up/Down and press A to replay
its conversation. Discovered landmarks also record short field notes.
Memories persist in the save.

Tavi is the cub rescued in the ravine. His camp dialogue changes as he
grows, and he leads the pride home at the end. Sena, Nara, Imani and Kora
are the four hunters on the duty roster. The water agreement determines
who brings the ridge warning and the closing words of the journey.
On the shared-water route, an Ash envoy visits the den after the finale.

Before the northern journey, an exposed den can face one additional
raid. Return to fight or assign a working den guard. A successful defense
keeps the food; an expired raid takes at most two portions, recorded in
the ledger. Nara's response reflects the actual result. Stocking the den
and hunting rebuild the reserve while the chapter objectives remain available.

In chapter 17, the HUD and map show two marked water choices. Approach
Splitrock Spring and press X to share it, or follow the east trail to its
gold ring and press Y to keep a separate water path.

If both shared food and fullness run out, the lion collapses from hunger.
On defeat, a short retreat scene shows the cause and any loss of food
before play resumes at the den. Story, territories and upgrades remain.
A completed journey stays open for exploration, encounters and family growth.

| Control | Action | Default keyboard |
| --- | --- | --- |
| Left stick / D-pad | Move | WASD / arrows |
| Right stick | Camera | R / F vertical |
| L1 / R1 | Turn camera | Q / E |
| A | Leap forward, bite, and spring back to the takeoff point / confirm | Space / Enter / K |
| B | Step back; tilt the stick and tap B to dodge that way / menu back | J / Backspace |
| X | Context action: collect, drink, feed, speak | I |
| Y | Roar / territory claim | U |
| L2 | Stalk | Z |
| R2 | Sprint | C |
| R3 | Hide / show the HUD | Controller right-stick click |
| Select | Journal / map / pride / skills | O |
| Start | Open pause menu / resume | P |

Input follows the player's Gizlet key mapping and A/B preference.
Movement is relative to the camera: left and right follow the screen,
and pushing up moves into the view. Stick deflection controls movement
speed. The right stick turns the view in the direction it is pushed;
Settings offers vertical inversion. The viewing direction is preserved
when you close the pause menu or journal, and when you continue a saved journey.
The B dodge has a jump animation: the lion pushes off with its hind legs,
tucks its paws in midair, and reaches forward before landing.
On Gizlet OS, choose **Save & exit game** from the Start menu to return
to the Launcher.

## Build

Rust stable, CMake, Python 3.11+ and libclang are required. The desktop
build compiles raylib's C sources. Gizlet OS packages link Runtime 1's
ARM64 raylib. ARM64 packaging uses Zig 0.15.2 (or `uv` to obtain it)
and `unsquashfs`, and downloads a SHA-256-pinned official Runtime image.
It does not compile C++.

Browser packages require Emscripten 7.0.1 and Rust's
`wasm32-unknown-emscripten` target. Activate the SDK with `emsdk_env.sh`
or set `EMSDK` to its installed directory. Both targets use the same Rust game,
renderer and embedded assets.

```
./scripts/dev.sh run
./scripts/dev.sh build
./scripts/dev.sh test
./scripts/dev.sh test-model
./scripts/dev.sh package
./scripts/dev.sh package wasm32-unknown-emscripten
./scripts/dev.sh serve
./scripts/preview.sh
```

Open `http://127.0.0.1:4173` after `serve` to play the browser build.
The page has on-screen controls and a switch for showing the current
keyboard labels. The hosted Gizlet player supplies its own controls.

`./scripts/preview.sh` opens a three.js model viewer on
`http://127.0.0.1:4175/web/preview/`. It reads `assets/models/savanna.spm`
directly, so every animal can be orbited, inspected per LOD, scrubbed
frame by frame and overlaid with its bone origins.

Packages are written to `dist/`, with version, targets and listing
metadata read from `gizlet.toml`. Each archive is audited before delivery:
file allowlist, checksums, permissions, executable format, Runtime ABI,
embedded Blender assets and host-path / credential patterns. To audit a package again:

```
python3 scripts/pack.py verify dist/com.reasno.savanna-pride-1.1.2-aarch64-unknown-linux-gnu-lite.gzl
```

To build the handheld and browser packages together:

```
./scripts/dev.sh package aarch64-unknown-linux-gnu wasm32-unknown-emscripten
```

## Blender assets

`assets/blender/savanna.blend` contains 111 editable meshes for the animals and
world. It includes UVs, armatures and eight keyed actions for ten animal models,
including separate adult male,
female and cub sculptures. Each animal has a 26-bone rig. The hips, ribs,
neck, jaw, segmented tail and four joints per leg can be posed independently.
Foot travel is calibrated to the distance the animal moves. Lions gather and
extend in a gallop, giraffes use a lateral walking sequence, and elephants
keep ground contact at running speed. Scenery includes
acacias, shrubs, grass, flowers, rocks, dens, territory stones, bones,
terrain, water and boundary meshes. Each asset has a named collection.
Enable its collection in Blender to edit it.

The male lion's continuous skin and mane are reconstructed from the CC0
Grab3D sculpt, with standing landmarks fitted to the game's bone rig.
The reference source, three-view studies and license are in
`references/open-models/`. Acacia crowns, thickets, grass and wildflowers
use silhouettes from the same reference library.

The shared material atlas uses generated surface swatches, with UVs and
vertex colors controlling their placement and tint. Provenance and hashes
are in `assets/models/textures.json`. Blender 5.3.1 exports three animal
detail levels and sampled bone matrices into `assets/models/savanna.spm`.
The runtime blends up to four bones at a joint and uses one transform for
rigid vertices. Models and materials are embedded in both
packages. Per-model triangle counts are recorded in `assets/models/manifest.json`.

```
./scripts/blender-models.sh export
```

`export` reads the edited `.blend` and updates the game assets. Rebuild and
run the model previews after exporting. `scripts/blender-models.sh create`
recreates the source scene from the modeling script and the game's collision
height field; it overwrites mesh edits in the `.blend`.
Terrain and blocking ridges must remain aligned with that collision data.

The camp has an open meeting ground, dry grass beds, an acacia canopy,
and a weathered granite kopje with an irregular outline and gently rounded
summit. Lions climb its broad sloping flank, jump and land on the rock,
look across the grassland, and return along the same slope.
Broken fissures and irregular mineral flecks give the exposed stone a
coarse weathered surface.
The elevated rock marks the camp from the surrounding grassland.
The rock triangles, shelter footprints and canopy volumes are shared
with the body and camera collision checks. `scripts/blender-models.sh camp`
rebuilds only the camp in the saved Blender scene and exports the assets;
other meshes and animal actions are preserved. Camp views are available
through `host.html?scene=camp-front`, `camp-side`, `camp-overview`, `camp-far`,
`camp-ramp` and `camp-summit`.

## Verify

```
./scripts/dev.sh test
npm ci --prefix web
web/node_modules/.bin/playwright install chromium
./scripts/dev.sh test-web
./scripts/dev.sh test-web --story
./scripts/dev.sh test-web --landscape
```

`test` runs rendering-independent progression, combat and persistence
checks, including a 25,000-frame mixed-input simulation, ground contact and
lion mesh deformation at all three detail levels. `test-model` checks
the camera, save and exit behavior, story replay and animal rendering;
it uses the desktop graphics dependency.
`test-web` runs
the compiled game through keyboard events and a simulated standard Gamepad
API controller, both on its own page and in a CSP-restricted frame with an
opaque origin and path prefix. It checks screen-relative movement, camera
direction, analog speed, deadzones, menu behavior and a hunt–collect–return
expedition using input controls. It also checks mapping, saves across reload,
backup recovery and screen sizes, then captures the current renderer.
Run `./scripts/dev.sh test-web --lifecycle` for the reload and focus checks.
They verify saving during a standalone page reload and on a Gizlet player
deactivation message while drawing is suspended. An installed Chromium
executable can be selected with `SAVANNA_BROWSER_EXECUTABLE`.
The story checks capture all 32 pages in both languages at 640×480 and
verify that reading pauses the simulation and completing a scene records it.
The native app checks cover replay and skipping from the journal.
The landscape checks load dry and restored water sources from saves,
verify full-map access and task actor timing, and capture matching views.

Terrain, rocks, water and vegetation use immutable indexed mesh buffers. A drawing
pass shares the camera matrix and caches the shader, diffuse texture and
color across those meshes. The animal pass keeps each model's indices and
texture coordinates in GPU buffers. Once per frame it uploads the positions
and lighting colors for the visible animated animals together. Four buffers
rotate so the next upload has its own space while the GPU draws earlier frames.
The shader selects desktop GLSL or GLES from the active runtime and uses
medium fragment precision on GLES. On Gizlet OS, 24 drawing buffers handle the
2D batches. Drawing resources are released before the custom batch and
window. The 640×480 handheld loop cap is 32; the default retains 4× MSAA.
The performance reference is
[Rust + raylib handheld performance](https://gizlet.io/blog/agent-raylib-performance).

For repeated rendering measurements, run the release executable with
`--benchmark water 960 --small` (also `ridge` or `pride`). It rotates the camera
and animates a fixed scene at balanced quality, discards 90 warmup frames,
then prints timing percentiles and exits without writing a save.
On Gizlet OS, run
`gizlet run com.reasno.savanna-pride --benchmark water 960`.
`SAVANNA_MESH_BUFFERS=1` selects the single-buffer comparison;
`SAVANNA_ACTOR_STREAM=0` selects a per-triangle stream for animated animals;
`SAVANNA_MSAA=0` disables MSAA for a separate handheld comparison.
Frame-loop timings include submission and presentation waits; they do not
measure physical panel scanout. Keep device, scene and settings identical
across trials.

After `./scripts/dev.sh web`, `./scripts/dev.sh model-views` captures
the actual lion mesh from multiple angles, at 640×480 and 1024×768, with
walk, run, jump, pounce, crouch and roar poses. Use `model-views --jump`
to capture just the 30 jump frames. The full set also includes the lioness,
cub and dark-maned rival. A browser preview is available at
`http://127.0.0.1:4173/host.html?scene=model-three-quarter` while serving.

Latest verification scope and hardware limitations are in `VALIDATION.md`.
After the southern claim, the task marker leads to Sena scraping sediment
from the spring outlet. Water flows along the bank, the pool rises and
shore colors recover over an 18-second field performance. It waits while
you are away and resumes from a saved checkpoint. The water agreement
also determines who meets you on the northern hoofprint trail: an Ash
scout on shared water, or Tavi on separate water. The guide walks ahead
and waits when you fall behind; both routes retain the same campaign goals.
`./scripts/dev.sh test-web --field-scenes` checks the outlet performance,
pause and reload, both guides and their waiting behavior at 640×480.
`cargo run --no-default-features --locked --example rare_wildlife` measures
solo and group combat with the same fixed encounter.
`node web/rare-wildlife-test.mjs` checks real controller attacks and hunting
assistance in the browser; `model-views --wildlife` captures both models
and their remains.
The Store workflow builds and tests both packages. A main-branch push
publishes to the development channel; a `v<version>` tag publishes to the
stable channel when a GitHub repository is connected.

## Progress

Gizlet OS saves use `GIZLET_SAVE_DIR`. Standalone desktop saves use
`~/.local/share/savanna-pride`. Browser saves use the Gizlet guest storage
bridge after it is ready. The game saves when you pause. In the browser it
also pauses and saves when the page goes into the background or the player
deactivates it. Settings changes are saved if play is interrupted. On
Gizlet OS, closing the game through the system menu also saves progress.
Native writes are atomic. Both versions retain a valid
previous checkpoint for recovery. New Journey requires confirmation before
replacing progress. No network connection is needed after assets have loaded.

## Art and license

Warm ochre grasslands, jade water and layered sandstone surround original
stylized animals. The lion has a continuous sculpted torso, layered
head-to-shoulder mane, rounded ears, amber eyes, a pale muzzle and a curved
tufted tail. Its four jointed legs use planted stance and lifted swing
phases; pouncing reaches with both forepaws and roaring opens the jaw.
Zebra stripes and hyena spots use the body's own surface with blended edges.
The lion's skin shares vertex colors across faces, the near-view legs use
smooth twelve-sided sections, and broad fur locks follow the mane continuously.
Distant hills draw as a smooth background outside the playable perimeter.
Art provenance is documented in ASSETS.md.
Original code and assets follow LICENSE; third-party components keep
their own notices.

Source images and generation records live in `assets/art/`.
`scripts/prepare-art.py` creates runtime textures and `scripts/store-art.py`
exports the listing cover, icon and pattern; both require Pillow.
`scripts/fonts.py FONT_SOURCE_DIRECTORY` uses fontTools to rebuild the
bundled CJK subset from the source font and OFL notices.
