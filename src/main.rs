mod animals;
mod app;
mod audio;
mod combat_sound;
mod geometry;
mod lake;
mod lion;
mod model_view;
mod platform;
mod scene;
mod ui;
use app::{App, Controls, Page};
use gizlet_device_input::Input;
use raylib_sys as r;
use savanna_pride::{
    content::*,
    game::Game,
    math::V2,
    world::{Body, height},
};

struct Runtime {
    app: App,
    scene: scene::Scene,
    ui: ui::Ui,
    audio: audio::Audio,
    input: Input,
    controls: Controls,
    armed: bool,
    suspended: bool,
    frames: u32,
    capture: Option<String>,
    model_view: Option<String>,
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
        let dt = unsafe { r::GetFrameTime() }.clamp(0.001, 0.05);
        let active = platform::active() || self.capture.is_some();
        if active {
            self.suspended = false;
            let f = self.input.read(unsafe { r::GetTime() });
            if !self.armed
                && f.mapped.bits() == 0
                && f.presses.iter().all(|b| !*b)
                && f.mapped.sticks.iter().all(|&(x, y)| x.hypot(y) < 0.2)
            {
                self.armed = true;
            }
            if self.armed && self.capture.is_none() {
                self.controls.read(&f);
                self.app.update(dt, &mut self.controls);
            }
        } else {
            self.suspend();
        }
        if self.app.settings.sound {
            for e in &self.app.game.events {
                self.audio.cue(*e);
            }
            if self.app.menu_sound {
                self.audio.play(7);
            }
        }
        self.app.game.events.clear();
        self.app.menu_sound = false;
        platform::resize();
        self.audio.update(
            dt,
            active && self.app.settings.music,
            self.app.page != Page::Play,
            self.app.game.animals.iter().any(|a| {
                a.alive()
                    && a.alert > 0.
                    && a.species.dangerous()
                    && a.pos.dist(self.app.game.player.pos) < 12.
            }),
        );
        let (w, h) = unsafe { (r::GetScreenWidth(), r::GetScreenHeight()) };
        unsafe {
            r::BeginDrawing();
            r::ClearBackground(geometry::rgb(0xaec4b0));
        }
        if let Some(name) = &self.model_view {
            model_view::draw(name);
        } else {
            if matches!(self.app.page, Page::Play | Page::Pause | Page::Retreat)
                && self.app.retreat_darkness() < 1.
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
        unsafe {
            r::EndDrawing();
        }
        self.frames += 1;
        platform::observe(&self.app, self.frames);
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
    unsafe {
        r::SetTraceLogLevel(r::TraceLogLevel::LOG_WARNING as i32);
        if cfg!(feature = "gizlet-os") {
            r::SetConfigFlags(r::ConfigFlags::FLAG_MSAA_4X_HINT as u32);
            r::InitWindow(0, 0, c"Savanna Pride".as_ptr());
        } else {
            r::SetConfigFlags(
                r::ConfigFlags::FLAG_WINDOW_RESIZABLE as u32
                    | r::ConfigFlags::FLAG_MSAA_4X_HINT as u32,
            );
            r::InitWindow(1024, 768, c"Savanna Pride".as_ptr());
            r::SetWindowMinSize(640, 480);
            if args.iter().any(|a| a == "--small") {
                r::SetWindowSize(640, 480);
            }
        }
        if !r::IsWindowReady() {
            eprintln!("Cannot initialize graphics");
            std::process::exit(1);
        }
        r::SetExitKey(0);
        r::rlSetClipPlanes(0.2, 240.);
        r::SetTargetFPS(platform::frame_cap());
    }
    let render_batch = geometry::RenderBatch::new();
    let mut app = App::load();
    let mut capture = None;
    let mut model_view = None;
    if args.first().is_some_and(|a| a == "--capture") && args.len() >= 3 {
        let name = &args[1];
        if name.starts_with("model-") {
            model_view = Some(name.clone());
        }
        app.game = Game::showcase(if name == "spring" || name == "spring-wide" {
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
            app.game.chapter = savanna_pride::campaign::OPEN_NORTH;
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
        capture = Some(args[2].clone());
    }
    let scene = scene::Scene::new(&app.world);
    let runtime = Runtime {
        app,
        scene,
        ui: ui::Ui::new(),
        audio: audio::Audio::new(),
        input: Input::default(),
        controls: Controls::default(),
        armed: false,
        suspended: false,
        frames: 0,
        capture,
        model_view,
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
        if runtime.capture.is_none() {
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
