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
- Animals must move continuously whenever visible. Entry, removal, relocation,
  respawn, chapter staging and save restoration must never teleport an animal
  within the player's view. Use walking routes and perform direct relocation
  only when both positions are outside every draw radius.
- Task NPCs appear only when their chapter and interaction state are active.
  Future task NPCs must not be rendered or exposed through interactions,
  targeting, labels or map markers before their debut.
- The elephant chapter temporarily sends ordinary prey out of view. They
  return after that chapter at the reduced population, which persists until
  the finale clears prey and the completed mainline restores a richer ecology.
- The game has no world calendar, day counter or daily settlement. Hunger,
  feeding, movement and combat keep their own continuous simulation.
- Camp raids retain their own saved trigger timer and encounter countdown;
  raids can trigger while the player is away from camp.
- Do not commit, push, create a remote or publish without user authorization.
- Do not compile C++ or run C++ tests on the local Mac.
- Publish development releases after build and package audits, then run logic,
  browser and gameplay regression against that exact published version.
  Do not gate development publication on regression. Stable publication needs
  passing regression and user authorization.
