#![recursion_limit = "256"]

mod animals;
mod app;
mod audio;
mod combat_sound;
mod geometry;
mod input_hints;
mod lion;
mod model_render;
mod model_view;
mod narration_assets;
mod platform;
mod profile;
mod scene;
mod ui;
use app::{App, Controls, Page};
use gizlet_device_input::Input;
use raylib_sys as r;
use savanna_pride::{
    assets,
    content::*,
    game::Game,
    math::V2,
    world::{Body, height},
};

fn music_scene(
    page: Page,
    chapter: usize,
    story_chapter: Option<usize>,
    fighting: bool,
) -> audio::MusicScene {
    if page == Page::Title {
        audio::MusicScene::Menu
    } else if matches!(chapter, 22 | 23) || page == Page::Story && story_chapter == Some(23) {
        audio::MusicScene::Victory
    } else if matches!(page, Page::Story | Page::Dialogue | Page::Retreat) {
        audio::MusicScene::Continue
    } else if fighting {
        audio::MusicScene::Battle
    } else {
        audio::MusicScene::Wild
    }
}

#[cfg(test)]
mod music_tests {
    use super::*;
    use audio::MusicScene;

    #[test]
    fn ending_restore_and_replay_select_victory() {
        assert_eq!(
            music_scene(Page::Story, 24, Some(23), false),
            MusicScene::Victory
        );
        assert_eq!(
            music_scene(Page::Story, 24, Some(23), true),
            MusicScene::Victory
        );
    }

    #[test]
    fn menu_and_completed_exploration_keep_their_own_music() {
        assert_eq!(
            music_scene(Page::Title, 24, Some(23), true),
            MusicScene::Menu
        );
        assert_eq!(
            music_scene(Page::Play, 24, Some(23), false),
            MusicScene::Wild
        );
        assert_eq!(
            music_scene(Page::Play, 24, Some(23), true),
            MusicScene::Battle
        );
    }

    #[test]
    fn ordinary_narrative_keeps_the_current_track() {
        for page in [Page::Story, Page::Dialogue, Page::Retreat] {
            assert_eq!(music_scene(page, 3, Some(2), true), MusicScene::Continue);
        }
        for chapter in [22, 23] {
            assert_eq!(
                music_scene(Page::Play, chapter, None, true),
                MusicScene::Victory
            );
        }
    }
}

struct Runtime {
    app: App,
    scene: scene::Scene,
    ui: ui::Ui,
    audio: audio::Audio,
    input: Input,
    controls: Controls,
    background: bool,
    armed: bool,
    suspended: bool,
    frames: u32,
    capture: Option<String>,
    model_view: Option<model_view::Studio>,
    profile: Option<profile::Profile>,
}
impl Runtime {
    fn suspend(&mut self) {
        self.armed = false;
        self.controls = Controls::default();
        if !self.suspended && self.capture.is_none() {
            self.app.focus_lost();
        }
        self.suspended = true;
    }
    fn frame(&mut self) {
        let started = unsafe { r::GetTime() };
        let dt = if self.capture.is_some() || self.profile.is_some() {
            1. / 32.
        } else {
            unsafe { r::GetFrameTime() }.clamp(0.001, 0.05)
        };
        let can_read = platform::active()
            || self.input.is_virtual()
            || self.capture.is_some()
            || self.profile.is_some();
        let active = can_read || self.background;
        if can_read {
            self.suspended = false;
            let f = self.input.read(unsafe { r::GetTime() });
            self.ui.hints.keyboard_active = f.keyboard_is_gamepad;
            if !self.armed
                && f.mapped.bits() == 0
                && f.presses.iter().all(|b| !*b)
                && f.mapped.sticks.iter().all(|&(x, y)| x.hypot(y) < 0.2)
            {
                self.armed = true;
            }
            if self.armed && self.capture.is_none() && self.profile.is_none() {
                self.controls.read(&f);
                self.app.update(dt, &mut self.controls);
            }
        } else if self.background {
            self.suspended = false;
            self.armed = false;
            self.controls = Controls::default();
            self.app.update(dt, &mut self.controls);
        } else {
            self.suspend();
        }
        if self.profile.is_some() {
            // Repeatable rendering load; simulation and saves stay untouched.
            self.app.clock = self.frames as f32 / 32.;
            self.app.camera.yaw += 0.004;
            self.app.game.player.phase = self.app.clock * 4.;
            self.app.game.player.speed = 3.;
            for animal in &mut self.app.game.animals {
                animal.phase = self.app.clock * 4.;
                animal.speed = 3.;
            }
        }
        if self.app.settings.sound {
            self.audio.cue_frame(&self.app.game.events);
            if self.app.menu_sound {
                self.audio.play(7);
            }
            if self.app.page == Page::Story {
                self.audio.play_story(
                    self.app.story_scene,
                    self.app.story_line,
                    self.app.settings.zh,
                    self.app.story_narration_variant(),
                );
            } else {
                self.audio.stop_story();
            }
        } else {
            self.audio.stop_story();
        }
        self.app.game.events.clear();
        self.app.menu_sound = false;
        platform::resize();
        let fighting = self.app.game.animals.iter().any(|a| {
            a.alive()
                && a.alert > 0.
                && a.species.dangerous()
                && a.pos.dist(self.app.game.player.pos) < 12.
        });
        let music_scene = music_scene(
            self.app.page,
            self.app.game.chapter,
            STORY_SCENES.get(self.app.story_scene).map(|s| s.chapter),
            fighting,
        );
        self.audio.update(
            dt,
            active && self.app.settings.music,
            matches!(
                self.app.page,
                Page::Pause | Page::Journal | Page::Settings | Page::Guide | Page::Confirm
            ),
            music_scene,
        );
        let (w, h) = unsafe { (r::GetScreenWidth(), r::GetScreenHeight()) };
        let updated = unsafe { r::GetTime() };
        unsafe {
            r::BeginDrawing();
            r::ClearBackground(geometry::rgb(0xaec4b0));
        }
        if let Some(studio) = &self.model_view {
            studio.draw();
        } else {
            if matches!(
                self.app.page,
                Page::Play | Page::Pause | Page::Retreat | Page::Dialogue
            ) && self.app.retreat_darkness() < 1.
            {
                self.app
                    .camera
                    .avoid_obstacles(&self.app.world, self.app.game.access(), dt);
                self.scene.draw(
                    &self.app.game,
                    &self.app.world,
                    &self.app.camera,
                    self.app.clock,
                    self.app.settings.quality,
                    w,
                    h,
                    self.app.collapse(),
                );
            }
            self.ui.draw(&self.app, w, h);
        }
        let drawn = unsafe { r::GetTime() };
        unsafe {
            r::EndDrawing();
        }
        if let Some(profile) = &mut self.profile {
            if profile.record(
                (updated - started) * 1000.,
                (drawn - updated) * 1000.,
                (unsafe { r::GetTime() } - started) * 1000.,
            ) {
                self.app.quit = true;
            }
        }
        self.frames += 1;
        platform::observe(&self.app, self.frames, &self.audio);
        if self.frames == 10 {
            if let Some(path) = &self.capture {
                unsafe {
                    let image = r::LoadImageFromScreen();
                    let exported = r::ExportImage(
                        image,
                        std::ffi::CString::new(path.as_str()).unwrap().as_ptr(),
                    );
                    r::UnloadImage(image);
                    if !exported {
                        eprintln!("Could not save capture: {path}");
                        std::process::exit(1);
                    }
                }
                self.app.quit = true;
            }
        }
    }
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let input = Input::default();
    let background = !cfg!(any(feature = "gizlet-os", target_os = "emscripten"))
        && (input.is_virtual()
            || std::env::var_os("GIZLET_BACKGROUND_MODE").is_some_and(|value| value == "1"));
    #[cfg(all(target_os = "macos", not(feature = "gizlet-os")))]
    let _activity = background.then(platform::macos_background::Activity::begin);
    unsafe {
        r::SetTraceLogLevel(r::TraceLogLevel::LOG_WARNING as i32);
        if cfg!(feature = "gizlet-os") {
            if platform::gizlet_msaa_enabled() {
                r::SetConfigFlags(r::ConfigFlags::FLAG_MSAA_4X_HINT as u32);
            }
            r::InitWindow(0, 0, c"Savanna Pride".as_ptr());
        } else {
            r::SetConfigFlags(
                r::ConfigFlags::FLAG_WINDOW_RESIZABLE as u32
                    | r::ConfigFlags::FLAG_MSAA_4X_HINT as u32
                    | if cfg!(target_os = "macos") {
                        r::ConfigFlags::FLAG_WINDOW_HIGHDPI as u32
                    } else {
                        0
                    }
                    | if background {
                        r::ConfigFlags::FLAG_WINDOW_UNFOCUSED as u32
                            | r::ConfigFlags::FLAG_WINDOW_ALWAYS_RUN as u32
                    } else {
                        0
                    },
            );
            let (width, height) = if args.iter().any(|a| a == "--small") {
                (640, 480)
            } else {
                (1024, 768)
            };
            r::InitWindow(width, height, c"Savanna Pride".as_ptr());
            r::SetWindowMinSize(640, 480);
        }
        if !r::IsWindowReady() {
            eprintln!("Cannot initialize graphics");
            std::process::exit(1);
        }
        #[cfg(all(target_os = "macos", not(feature = "gizlet-os")))]
        if background {
            platform::macos_background::order_window_back();
        }
        r::SetExitKey(0);
        r::rlSetClipPlanes(0.2, 240.);
        r::SetTargetFPS(platform::frame_cap());
    }
    let render_batch = geometry::RenderBatch::new();
    let mut app = App::load();
    let mut capture = None;
    let mut model_view = None;
    let benchmark = args.first().is_some_and(|a| a == "--benchmark");
    if args
        .first()
        .is_some_and(|a| a == "--capture" || a == "--benchmark")
        && args.len() >= 3
    {
        let name = &args[1];
        if name.starts_with("model-") {
            model_view = Some(name.clone());
        }
        app.game = Game::showcase(if name.starts_with("camp-") {
            "pride"
        } else if name == "spring" || name == "spring-wide" {
            "field-pact"
        } else {
            name
        });
        app.has_save = false;
        app.page = Page::Play;
        app.camera = scene::Camera::new(app.game.player.pos);
        app.camera.yaw = -0.48;
        app.settings.zh = args.iter().any(|a| a == "--zh");
        app.game.player.yaw = 0.4;
        if name.starts_with("tableau-") {
            app.camera = scene::Camera::new(app.game.campaign.guide);
            app.camera.yaw = -0.7;
            app.camera.pitch = 0.27;
            app.camera.distance = 16.;
        }
        if name.starts_with("camp-") {
            app.game.player.pos = CAMP + V2::new(0., -3.8);
            app.camera = scene::Camera::new(CAMP + V2::new(0., 1.));
            app.camera.yaw = if name == "camp-side" { 0.8 } else { 0. };
            app.camera.pitch = if name == "camp-overview" { 0.68 } else { 0.38 };
            app.camera.distance = if name == "camp-far" { 38. } else { 17. };
            if name == "camp-summit" {
                app.game.player.pos = CAMP + V2::new(0., 9.5);
                app.game.player.yaw = std::f32::consts::PI;
                app.camera = scene::Camera::new(app.game.player.pos);
                app.camera.yaw = 0.45;
                app.camera.pitch = 0.16;
                app.camera.distance = 10.5;
                app.game.chapter = 23;
                app.game.pride.cub = true;
                app.game.pride.pos = CAMP + V2::new(1.6, 10.2);
                app.game.pride.yaw = std::f32::consts::PI;
                app.game.campaign.guide = CAMP + V2::new(-1.1, 9.4);
            }
            if name == "camp-slope" {
                app.game.player.pos = CAMP + V2::new(5.2, -2.5);
                app.game.player.yaw = 0.;
                app.camera = scene::Camera::new(CAMP + V2::new(0., 1.));
                app.camera.yaw = -0.4;
                app.camera.pitch = 0.6;
                app.camera.distance = 24.;
            }
        }
        if name == "spring" || name == "spring-wide" {
            app.game.player.pos = SPRING + V2::new(2., 6.);
            app.camera = scene::Camera::new(SPRING + V2::new(0., 1.));
            app.camera.yaw = 3.4;
            app.camera.pitch = if name == "spring" { 0.62 } else { 0.36 };
            app.camera.distance = if name == "spring" { 10.5 } else { 23. };
            app.game.player.yaw = 3.4;
        }
        if name.starts_with("melee-") {
            app.game.player.yaw = std::f32::consts::PI;
            app.camera.focus = V2::new(0., -18.15);
            app.camera.yaw = 1.46;
            app.camera.pitch = 0.22;
            app.camera.distance = 8.5;
        }
        if name.starts_with("combat-") {
            app.game.player.yaw = std::f32::consts::PI;
            app.camera.yaw = app.game.player.yaw - if name == "combat-melee" { 0.56 } else { 0. };
            app.camera.pitch = 0.48;
        }
        if name == "pride" {
            app.camera.yaw = -0.48;
            app.camera.pitch = 0.3;
            app.camera.distance = 9.;
            app.game.player.yaw = 2.8;
            app.game.chapter = 8;
            app.game.territories[0] = true;
            app.game.player.level = 6;
            app.game.player.points = 5;
        }
        if name == "water" {
            app.camera.yaw = 0.9;
        }
        if name == "field-water" {
            app.camera.yaw = std::f32::consts::FRAC_PI_2;
            app.game.player.yaw = app.camera.yaw;
        }
        if name == "field-pact" {
            app.camera.yaw = std::f32::consts::FRAC_PI_2;
            app.game.player.yaw = app.camera.yaw;
            app.camera.pitch = 0.43;
        }
        if name == "edge" {
            app.camera.yaw = 0.87;
        }
        if name.starts_with("foothill") {
            app.camera.yaw = 3.02;
        }
        if name.starts_with("journey-") {
            let direction = (app.game.objective_pos() - app.game.player.pos).angle();
            app.game.player.yaw = direction;
            app.camera.yaw = direction;
        }
        if name.starts_with("encounter-") {
            if let Some(e) = &app.game.wild.encounter {
                let direction = (e.pos - app.game.player.pos).angle();
                app.game.player.yaw = direction;
                app.camera.yaw = direction;
                app.camera.focus += (e.pos - app.game.player.pos) * 0.2;
                app.camera.pitch = 0.53;
            }
        }
        if name == "outpost" {
            app.camera.yaw = -std::f32::consts::FRAC_PI_2;
            app.game.player.yaw = app.camera.yaw;
            app.camera.pitch = 0.44;
        }
        if name == "water-choice" {
            app.game.chapter = 16;
            app.game.territories = [true, true, false];
        }
        if name == "ridge" {
            app.camera.yaw = 3.35;
            app.camera.pitch = 0.58;
            app.game.player.yaw = std::f32::consts::PI;
            let p = app
                .world
                .resolve_body(app.game.player.pos, app.game.player.yaw, Body::LION);
            app.game.player.pos = p;
            app.camera.focus = p;
            app.camera.y = height(p) + 1.1;
        }
        if name == "journal" || name == "field-pact-atlas" {
            app.page = Page::Journal;
            app.tab = 0;
        }
        if name == "growth" {
            app.page = Page::Journal;
            app.tab = 2;
            app.game.player.skills = [2, 1, 1];
            app.game.player.points = 2;
            app.game.player.level = 7;
        }
        if matches!(name.as_str(), "den" | "den-assignment") {
            app.game = Game::showcase("pride");
            app.game.chapter = 24;
            app.game.campaign.nara_joined = true;
            app.game.campaign.sisters_joined = true;
            app.game.territories = [true; 3];
            app.game.pride.stores = 14;
            app.game.update(0.016, Default::default(), &app.world);
            app.page = Page::Journal;
            app.tab = 3;
            if name == "den-assignment" {
                app.choice = 1;
                app.duty_menu = Some(1);
            }
        }
        if name == "den-food-book" {
            app.page = Page::Journal;
            app.tab = 3;
            app.food_book_open = true;
        }
        if let Some(i) = name
            .strip_prefix("story-")
            .and_then(|n| n.parse::<usize>().ok())
        {
            if let Some(story) = STORY_SCENES.get(i) {
                app.page = Page::Story;
                app.game.chapter = story.chapter;
                app.story_scene = i;
                app.story_line = usize::from(i != 0);
            }
        }
        if name == "title" {
            app.page = Page::Title;
        }
        if name == "retreat" {
            app.game.player.hunger = 0.;
            app.game.pride.stores = 0;
            app.game.update(0.016, Default::default(), &app.world);
            app.page = Page::Retreat;
            app.retreat_card = app.game.retreat;
            app.retreat_clock = 1.2;
        }
        app.photo = args.iter().any(|a| a == "--photo");
        if !benchmark {
            capture = Some(args[2].clone());
        }
    }
    if benchmark {
        app.settings.quality = 1;
        app.settings.music = false;
        app.settings.sound = false;
    }
    let scene = scene::Scene::new(&app.world);
    let model_view = model_view
        .as_deref()
        .map(|name| model_view::prepare(name, scene.model_texture()));
    let runtime = Runtime {
        app,
        scene,
        ui: ui::Ui::new(&input.config),
        audio: audio::Audio::new(),
        input,
        controls: Controls::default(),
        background,
        armed: false,
        suspended: false,
        frames: 0,
        capture,
        model_view,
        profile: benchmark.then(|| {
            profile::Profile::new(args.get(2).and_then(|s| s.parse().ok()).unwrap_or(960))
        }),
    };
    #[cfg(not(target_os = "emscripten"))]
    {
        let mut runtime = runtime;
        if let Err(e) = platform::watch_exit() {
            eprintln!("Could not watch for system exit: {e}");
        }
        while !runtime.app.quit && !platform::exit_requested() && !unsafe { r::WindowShouldClose() }
        {
            runtime.frame();
        }
        if runtime.capture.is_none() && runtime.profile.is_none() {
            runtime.app.checkpoint_on_exit();
        }
        drop(runtime);
        drop(render_batch);
        unsafe {
            r::CloseWindow();
        }
    }
    #[cfg(target_os = "emscripten")]
    {
        unsafe extern "C" {
            fn emscripten_set_main_loop_arg(
                callback: extern "C" fn(*mut std::ffi::c_void),
                arg: *mut std::ffi::c_void,
                fps: i32,
                simulate_infinite_loop: i32,
            );
        }
        extern "C" fn tick(ptr: *mut std::ffi::c_void) {
            let rt = unsafe { &mut *ptr.cast::<Runtime>() };
            // The hosted player owns navigation; leaving returns to the title.
            if rt.app.quit && rt.capture.is_none() {
                rt.app.quit = false;
                rt.app.page = Page::Title;
                rt.app.choice = 0;
            }
            rt.frame();
        }
        extern "C" fn checkpoint(ptr: *mut std::ffi::c_void) {
            unsafe { &mut *ptr.cast::<Runtime>() }.suspend();
        }
        unsafe {
            // Both callbacks run on the browser's main thread for the life of the page.
            let ptr = Box::into_raw(Box::new(runtime)).cast();
            // Emscripten's main loop retains drawing resources for the page lifetime.
            std::mem::forget(render_batch);
            platform::savanna_register_checkpoint(checkpoint, ptr);
            emscripten_set_main_loop_arg(tick, ptr, 0, 1);
        }
    }
}
