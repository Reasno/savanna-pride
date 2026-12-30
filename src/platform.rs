#[cfg(target_os = "emscripten")]
use savanna_pride::save::SaveData;

#[cfg(target_os = "emscripten")]
unsafe extern "C" {
    fn savanna_active() -> i32;
    fn savanna_load(backup: i32) -> *const std::ffi::c_char;
    fn savanna_free(ptr: *const std::ffi::c_char);
    fn savanna_save(json: *const std::ffi::c_char, keep_primary: i32) -> i32;
    pub fn savanna_register_checkpoint(
        callback: extern "C" fn(*mut std::ffi::c_void),
        runtime: *mut std::ffi::c_void,
    );
    fn savanna_width() -> i32;
    fn savanna_height() -> i32;
    fn savanna_observe(page: i32, x: f32, z: f32, time: f32, chapter: i32, zh: i32, frame: i32);
    fn savanna_inspection_enabled() -> i32;
    fn savanna_inspect(json: *const std::ffi::c_char);
}
pub fn observe(app: &crate::app::App, frame: u32, audio: &crate::audio::Audio) {
    #[cfg(target_os = "emscripten")]
    unsafe {
        savanna_observe(
            app.page as i32,
            app.game.player.pos.x,
            app.game.player.pos.z,
            app.game.motion_phase,
            app.game.chapter as i32,
            i32::from(app.settings.zh),
            frame as i32,
        );
        // Read-only diagnostics for browser control and expedition tests.
        if savanna_inspection_enabled() != 0 {
            // The inspection API describes logical controls for deterministic tests.
            static LOGICAL_HINTS: std::sync::LazyLock<crate::input_hints::InputHints> =
                std::sync::LazyLock::new(|| {
                    crate::input_hints::InputHints::new(&gizlet_device_input::InputConfig::default())
                });
            let logical = |t: savanna_pride::content::Text| {
                LOGICAL_HINTS.render(t.get(app.settings.zh)).into_owned()
            };
            let camera = app.camera.raylib();
            let (solid_pos, solid_radius, solid_gap) = app.world.nearest_gap(app.game.player.pos);
            let body = savanna_pride::world::Body::LION;
            let extents = body.extents(app.game.player.yaw);
            let combat = app.game.combat_hint(&app.world);
            let chapters: Vec<_> = savanna_pride::content::CHAPTERS
                .iter()
                .map(|chapter| {
                    serde_json::json!({
                        "title": chapter.title.get(app.settings.zh),
                        "goal": chapter.goal.get(app.settings.zh),
                        "context": chapter.description.get(app.settings.zh),
                        "hint": logical(chapter.hint),
                    })
                })
                .collect();
            let mut data = serde_json::json!({
                "music": audio.inspection(),
                "game": app.game,
                "ground_height": savanna_pride::world::height(app.game.player.pos),
                "camp_rock_height": savanna_pride::world::camp_rock_height(app.game.player.pos),
                "camera": {
                    "yaw": app.camera.yaw,
                    "pitch": app.camera.pitch,
                    "position": [camera.position.x, camera.position.y, camera.position.z],
                    "target": [camera.target.x, camera.target.y, camera.target.z],
                },
                "bounds": [
                    savanna_pride::world::PLAY_X,
                    savanna_pride::world::PLAY_Z_NEG,
                    savanna_pride::world::PLAY_Z_POS,
                ],
                "access": [app.game.access().east, app.game.access().north],
                "access_ridges": app.game.access().ridges().map(|ridge| ridge.map(|points| points.to_vec())),
                "landscape": app.game.landscape(),
                "field_actors": app.game.field_actors(),
                "water_scene": app.game.narrative.water_scene,
                "food_plan": app.game.food_plan(),
                "food_capacity": app.game.food_capacity(),
                "mission_progress": app.game.progress(),
                "food_today": app.game.food_today(),
                "food_book_open": app.food_book_open,
                "interaction": logical(app.game.context_in(&app.world)),
                "combat_prompt": combat.map(|hint| logical(hint.cue.prompt(app.game.player.stamina))),
                "in_combat": app.game.in_combat(),
                "stalking": app.game.player.stalking,
                "combat_bearing": combat.map(|hint| hint.bearing(app.game.player.pos, app.camera.yaw).get(app.settings.zh)),
                "duty_menu": app.duty_menu,
                "duty_forecast": app.duty_menu.and_then(|i| app.game.duty_choices(app.choice).nth(i))
                    .map(|duty| app.game.forecast(Some((app.choice, duty)))),
                "raid_chance": app.game.raid_chance(None),
                "duty_raid_forecast": app.duty_menu.and_then(|i| app.game.duty_choices(app.choice).nth(i))
                    .map(|duty| app.game.raid_chance(Some((app.choice, duty)))),
                "nearest_solid": {
                    "x": solid_pos.x,
                    "z": solid_pos.z,
                    "radius": solid_radius,
                    "gap": solid_gap,
                },
                "body_clear": app.world.body_clear(app.game.player.pos, app.game.player.yaw, body),
                "body_gap": app.world.body_gap(app.game.player.pos, app.game.player.yaw, body),
                "body_extents": [[extents.0.x, extents.0.z], [extents.1.x, extents.1.z]],
                "camera_clear": app.game.access().camera_clear(&app.world, savanna_pride::math::V2::new(camera.position.x, camera.position.z), camera.position.y),
                "objective": app.game.objective().map(|o| serde_json::json!({"x":o.0.x,"z":o.0.z,"label":logical(o.1)})),
                "choice": app.choice,
                "tab": app.tab,
                "story": [app.story_scene, app.story_line],
                "localized_chapters": chapters,
                "story_text": if app.page == crate::app::Page::Story {
                    Some(serde_json::json!({
                        "title": savanna_pride::content::STORY_SCENES[app.story_scene].title.get(app.settings.zh),
                        "words": app.story_words().get(app.settings.zh),
                        "next": logical(app.story_next()),
                    }))
                } else { None },
                "dialogue": [app.dialogue_id, app.dialogue_line],
                "memories_open": app.memories_open,
                "subtitle": app.game.narrative.subtitle.as_ref().filter(|_| app.field_subtitle_visible()).map(|s| {
                    serde_json::json!({"speaker":if app.settings.zh { "旁白" } else { "Narrator" }, "text":logical(app.game.dialogue_words(s.dialogue, s.line))})
                }),
                "retreat_darkness": app.retreat_darkness(),
                "invert_y": app.settings.invert_y,
                "hud_controls": app.settings.hud_controls,
                "photo": app.photo,
            });
            data["radar_map"] = serde_json::json!(app.settings.radar_map);
            data["opening_elapsed"] = serde_json::json!(app.opening_elapsed);
            data["replays_open"] = serde_json::json!(app.replays_open);
            data["journey_art_scene"] = serde_json::json!(app.journey_art_index());
            data["camera"]["distance"] = serde_json::json!(app.camera.distance);
            data["field_prompt"] = logical(app.game.context_in(&app.world)).into();
            data["notices"] = serde_json::json!(
                app.game
                    .notices
                    .iter()
                    .map(|n| n.text.get(app.settings.zh))
                    .collect::<Vec<_>>()
            );
            data["objective_marker"] = serde_json::json!(crate::ui::objective_marker(
                app,
                raylib_sys::GetScreenWidth() as f32 * 480. / raylib_sys::GetScreenHeight() as f32
            ));
            data["purple_marker"] = serde_json::json!(crate::ui::purple_marker(
                app,
                raylib_sys::GetScreenWidth() as f32 * 480. / raylib_sys::GetScreenHeight() as f32
            ));
            data["wet_season"] = serde_json::json!(app.game.wet_season());
            data["mainline_scene_caption"] = serde_json::json!(
                app.game
                    .mainline_scene_caption()
                    .filter(|_| !app.photo && app.page == crate::app::Page::Play)
                    .map(|(speaker, words)| (
                        speaker.map(|text| text.get(app.settings.zh)),
                        words.get(app.settings.zh)
                    ))
            );
            data["jump_landing"] = serde_json::json!(app.game.player.landing);
            data["story_choice_active"] = serde_json::json!(app.story_choice_active());
            data["duty_delay"] = serde_json::json!(
                app.game
                    .duty_delay(app.choice.min(3), app.game.duty(app.choice.min(3)))
                    .map(|reason| reason.get(app.settings.zh))
            );
            data["toast"] = serde_json::json!(
                app.toast
                    .as_ref()
                    .map(|(text, _)| text.get(app.settings.zh))
            );
            data["water_offset"] =
                serde_json::json!([app.game.water_offset(0), app.game.water_offset(1)]);
            data["water_levels"] = serde_json::json!(app.game.water_levels());
            data["instinct_performance_text"] =
                serde_json::json!(app.game.instinct_performance_text().map(logical));
            data["chapter_goal"] = app.game.chapter_brief().0.get(app.settings.zh).into();
            data["chapter_context"] = logical(app.game.chapter_brief().1).into();
            data["objective_hint"] = logical(app.game.objective_hint()).into();
            data["briefing"] = app.current_briefing().map(logical).into();
            data["briefing_remaining"] = app.briefing_remaining.into();
            let json = std::ffi::CString::new(data.to_string()).unwrap();
            savanna_inspect(json.as_ptr());
        }
    }
    #[cfg(not(target_os = "emscripten"))]
    let _ = (app, frame, audio);
}
pub fn resize() {
    #[cfg(target_os = "emscripten")]
    unsafe {
        let (w, h) = (savanna_width(), savanna_height());
        if w > 0
            && h > 0
            && (raylib_sys::GetScreenWidth() != w || raylib_sys::GetScreenHeight() != h)
        {
            raylib_sys::SetWindowSize(w, h);
        }
    }
}
#[cfg(all(target_os = "macos", not(feature = "gizlet-os")))]
#[path = "macos_background.rs"]
pub mod macos_background;

pub fn active() -> bool {
    #[cfg(target_os = "emscripten")]
    {
        unsafe { savanna_active() != 0 }
    }
    #[cfg(not(target_os = "emscripten"))]
    {
        unsafe { raylib_sys::IsWindowFocused() }
    }
}

#[cfg(all(unix, not(target_os = "emscripten")))]
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(all(unix, not(target_os = "emscripten")))]
static EXIT_REQUESTED: AtomicBool = AtomicBool::new(false);

#[cfg(not(target_os = "emscripten"))]
pub fn watch_exit() -> std::io::Result<()> {
    #[cfg(unix)]
    {
        extern "C" fn request_exit(_: libc::c_int) {
            EXIT_REQUESTED.store(true, Ordering::Relaxed);
        }
        // Gizlet sends SIGTERM to end a foreground app. Leave saving and
        // graphics teardown to the game loop on the main thread.
        unsafe {
            let mut action: libc::sigaction = std::mem::zeroed();
            action.sa_sigaction = request_exit as *const () as libc::sighandler_t;
            action.sa_flags = libc::SA_RESTART;
            libc::sigemptyset(&mut action.sa_mask);
            if libc::sigaction(libc::SIGTERM, &action, std::ptr::null_mut()) != 0 {
                return Err(std::io::Error::last_os_error());
            }
        }
    }
    Ok(())
}

#[cfg(not(target_os = "emscripten"))]
pub fn exit_requested() -> bool {
    #[cfg(unix)]
    {
        EXIT_REQUESTED.load(Ordering::Relaxed)
    }
    #[cfg(not(unix))]
    {
        false
    }
}

#[cfg(target_os = "emscripten")]
fn read_save(backup: i32) -> Option<Result<SaveData, String>> {
    unsafe {
        let p = savanna_load(backup);
        if p.is_null() {
            return None;
        }
        let result = SaveData::decode(std::ffi::CStr::from_ptr(p).to_bytes());
        savanna_free(p);
        Some(result)
    }
}
#[cfg(target_os = "emscripten")]
pub fn load() -> Result<SaveData, String> {
    let mut error = None;
    for backup in 0..=1 {
        if let Some(result) = read_save(backup) {
            match result {
                Ok(data) => return Ok(data),
                Err(message) => error = Some(message),
            }
        }
    }
    error.map_or_else(|| Ok(Default::default()), Err)
}
#[cfg(target_os = "emscripten")]
pub fn save(data: &SaveData) -> std::io::Result<()> {
    let json = std::ffi::CString::new(serde_json::to_string(data)?)?;
    SaveData::decode(json.as_bytes()).map_err(std::io::Error::other)?;
    let keep_primary = read_save(0).is_some_and(|result| result.is_ok());
    if unsafe { savanna_save(json.as_ptr(), i32::from(keep_primary)) } == 1 {
        Ok(())
    } else {
        Err(std::io::Error::other("Browser storage is unavailable"))
    }
}

pub fn gizlet_msaa_enabled() -> bool {
    match std::env::var("SAVANNA_MSAA").as_deref() {
        Ok("0") => false,
        Ok("1") => true,
        _ => !std::fs::read("/proc/device-tree/compatible").is_ok_and(|compatible| {
            compatible.split(|&b| b == 0).any(|board| {
                board == b"gameconsole,r36s" || board.starts_with(b"gameconsole,r36s-")
            })
        }),
    }
}

pub fn frame_cap() -> i32 {
    if !cfg!(feature = "gizlet-os") {
        return 60;
    }
    // Leave a little headroom for presentation on the R36S. The same
    // 640×480 scene can miss flips when the loop runs at exactly 30 Hz.
    if unsafe { (raylib_sys::GetScreenWidth(), raylib_sys::GetScreenHeight()) } == (640, 480) {
        32
    } else {
        30
    }
}
