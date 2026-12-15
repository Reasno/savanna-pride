# Savanna Pride

Read README.md for the game, controls and build commands.

- Rust + raylib 6.0; Gizlet OS ARM64 and Emscripten browser packages share
  simulation, art and input behavior.
- Gameplay is deterministic and rendering-independent in the library.
  Use `scripts/dev.sh test` for meaningful progression and save checks.
- Read controllers and keyboards through gizlet-device-input v2.0.0.
- All saves belong under GIZLET_SAVE_DIR, or the browser guest storage.
- Keep binaries, caches, temporary captures and test saves outside the
  project; final packages belong in dist/.
- Read generated art before shipping. Never ship an image-generation
  pending/error response. Record provenance and actual production method.
- Author animals, skeletal actions and scenery in `assets/blender/savanna.blend`.
  Use `scripts/blender-models.sh export` after editing; keep runtime model
  rendering driven by those exported assets. Regeneration with `create`
  overwrites Blender mesh edits.
- Use `references/open-models/README.zh.md` for the CC0 modeling library.
  Check silhouettes in side, front and top views before painting. Use
  species-matched anatomy and real motion to check joint placement and gait.
- Keep terrain, blocking ridges and tree canopies aligned with the collision
  inputs exported by `examples/blender_world.rs`.
- Store screenshots must come from the game, with no diagnostic overlays.
- Native UI must be legible at 640x480 and adapt to 1024x768 and wide windows.
- Do not claim handheld performance without measurements on a real device.
- Do not commit, push, create a remote or publish without user authorization.
- Do not compile C++ or run C++ tests on the local Mac.
- Publish development releases after build and package audits, then run logic,
  browser and gameplay regression against that exact published version.
  Do not gate development publication on regression. Stable publication needs
  passing regression and user authorization.
