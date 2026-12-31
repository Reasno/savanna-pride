use crate::scene::Camera;
use gizlet_device_input::{Button as B, Frame};
use savanna_pride::{content::*, game::*, math::*, save::*, world::World};
#[cfg(not(target_os = "emscripten"))]
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Title,
    Play,
    Pause,
    Journal,
    Settings,
    Guide,
    Confirm,
    Story,
    Retreat,
    Dialogue,
}

pub const PAUSE_OPTIONS: &[Text] = &[
    Text("Return to the wild", "返回旷野"),
    Text("Open journal", "打开日志"),
    Text("Settings", "设置"),
    Text("Save & return to title", "保存并返回标题"),
    #[cfg(not(target_os = "emscripten"))]
    Text("Save & exit game", "保存并退出"),
];

const RETREAT_BLACK_AT: f32 = 0.78;
const RETREAT_HOME_AT: f32 = 1.02;
const RETREAT_REVEAL_AT: f32 = 2.18;
const RETREAT_END_AT: f32 = 2.66;

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
#[derive(Default)]
pub struct Controls {
    held: u32,
    pressed: u32,
    pub movement: V2,
    pub camera: V2,
    nav: i32,
    repeat: f32,
}
impl Controls {
    pub fn read(&mut self, f: &Frame) {
        let held = f.mapped.bits();
        self.pressed = held & !self.held;
        for b in B::ALL {
            if f.presses[b as usize] {
                self.pressed |= b.bit();
            }
        }
        self.held = held;
        let (x, y) = f.mapped.sticks[0];
        let dx = i32::from(self.down(B::Right)) - i32::from(self.down(B::Left));
        let dz = i32::from(self.down(B::Down)) - i32::from(self.down(B::Up));
        self.movement = V2::new(
            if dx != 0 { dx as f32 } else { x },
            if dz != 0 { dz as f32 } else { y },
        );
        let (x, y) = f.mapped.sticks[1];
        self.camera = V2::new(x, y);
    }
    pub fn hit(&self, b: B) -> bool {
        self.pressed & b.bit() != 0
    }
    pub fn down(&self, b: B) -> bool {
        (self.held | self.pressed) & b.bit() != 0
    }
    fn movement_and_jump(&self, camera_yaw: f32, facing: f32) -> (V2, bool) {
        let forward = V2::from_angle(camera_yaw);
        // The view looks along +forward with +Y up: screen-right is forward × up.
        let right = V2::new(-forward.z, forward.x);
        let movement = right * self.movement.x + forward * (-self.movement.z);
        let strength = movement.len();
        let jump = self.hit(B::B)
            && strength > 0.05
            // Keep exactly sideways input in the dodge half despite float roundoff.
            && movement.dot(V2::from_angle(facing)) > strength * 1e-6;
        (movement, jump)
    }
    pub fn navigate(&mut self, dt: f32, horizontal: bool) -> i32 {
        let axis = if horizontal {
            self.movement.x
        } else {
            self.movement.z
        };
        let dir = if axis > 0.4 {
            1
        } else if axis < -0.4 {
            -1
        } else {
            0
        };
        if dir == 0 {
            self.nav = 0;
            self.repeat = 0.;
            return 0;
        }
        if dir != self.nav {
            self.nav = dir;
            self.repeat = 0.35;
            return dir;
        }
        self.repeat -= dt;
        if self.repeat <= 0. {
            self.repeat = 0.13;
            dir
        } else {
            0
        }
    }
}
pub struct App {
    pub page: Page,
    pub previous: Page,
    pub choice: usize,
    pub tab: usize,
    pub game: Game,
    pub settings: Settings,
    pub world: World,
    pub camera: Camera,
    pub opening_elapsed: Option<f32>,
    pub clock: f32,
    pub quit: bool,
    pub has_save: bool,
    pub save_error: bool,
    pub saved: f32,
    pub toast: Option<(Text, f32)>,
    pub photo: bool,
    pub menu_sound: bool,
    pub story_scene: usize,
    pub story_line: usize,
    pub story_art_only: bool,
    pub duty_menu: Option<usize>,
    pub food_book_open: bool,
    pub retreat_clock: f32,
    pub retreat_card: Option<Retreat>,
    pub memories_open: bool,
    pub replays_open: bool,
    pub journal_map_return: Option<usize>,
    journal_story_choice: usize,
    pub dialogue_id: usize,
    pub dialogue_line: usize,
    dialogue_return: Page,
    story_return: Page,
    #[cfg(not(target_os = "emscripten"))]
    path: PathBuf,
    save_clock: f32,
    settings_dirty: bool,
    menu_held_attack: bool,
    briefing: Option<(usize, Text)>,
    pub briefing_remaining: f32,
}
impl App {
    pub fn load() -> Self {
        #[cfg(not(target_os = "emscripten"))]
        let directory = match std::env::var_os("GIZLET_SAVE_DIR") {
            Some(value) => PathBuf::from(value),
            None => {
                #[cfg(windows)]
                {
                    std::env::var_os("LOCALAPPDATA")
                        .map(PathBuf::from)
                        .unwrap_or_else(|| PathBuf::from("."))
                        .join("savanna-pride")
                }
                #[cfg(unix)]
                {
                    std::env::var_os("HOME")
                        .map(PathBuf::from)
                        .unwrap_or_else(|| PathBuf::from("."))
                        .join(".local/share/savanna-pride")
                }
                #[cfg(not(any(windows, unix)))]
                PathBuf::from(".")
            }
        };
        #[cfg(not(target_os = "emscripten"))]
        let path = directory.join("journey.json");
        #[cfg(not(target_os = "emscripten"))]
        let result = SaveData::load_checkpoint(&path);
        #[cfg(target_os = "emscripten")]
        let result = crate::platform::load();
        let failed = result.is_err();
        let data = result.unwrap_or_default();
        let has_save = data.game.is_some();
        let mut game = data.game.unwrap_or_else(Game::default);
        game.repair_opening_meal();
        let mut camera = Camera::new(game.player.pos);
        camera.y += game.player.jump;
        camera.yaw = game.player.yaw;
        if let Some(view) = data.view {
            camera.yaw = view.yaw;
            camera.pitch = view.pitch;
        }
        Self {
            page: Page::Title,
            previous: Page::Title,
            choice: 0,
            tab: 0,
            game,
            settings: data.settings,
            world: World::new(),
            camera,
            opening_elapsed: None,
            clock: 0.,
            quit: false,
            has_save,
            save_error: failed,
            saved: 0.,
            toast: None,
            photo: false,
            menu_sound: false,
            story_scene: 0,
            story_line: 0,
            story_art_only: false,
            duty_menu: None,
            food_book_open: false,
            retreat_clock: 0.,
            retreat_card: None,
            memories_open: false,
            replays_open: false,
            journal_map_return: None,
            journal_story_choice: 0,
            dialogue_id: 0,
            dialogue_line: 0,
            dialogue_return: Page::Play,
            story_return: Page::Play,
            #[cfg(not(target_os = "emscripten"))]
            path,
            save_clock: 0.,
            settings_dirty: false,
            menu_held_attack: false,
            briefing: None,
            briefing_remaining: 0.,
        }
    }
    pub fn save(&mut self) {
        let data = SaveData {
            schema: SAVE_SCHEMA,
            settings: self.settings.clone(),
            game: self.has_save.then(|| self.game.clone()),
            view: self.has_save.then_some(SavedView {
                yaw: if self.opening_elapsed.is_some() {
                    self.game.player.yaw
                } else {
                    self.camera.yaw
                },
                pitch: if self.opening_elapsed.is_some() {
                    Camera::OPENING_PITCH
                } else {
                    self.camera.pitch
                },
            }),
        };
        #[cfg(not(target_os = "emscripten"))]
        let result = data.write(&self.path);
        #[cfg(target_os = "emscripten")]
        let result = crate::platform::save(&data);
        self.save_error = result.is_err();
        if !self.save_error {
            self.game.save_due = false;
            self.save_clock = 0.;
            self.settings_dirty = false;
            self.saved = 2.;
        }
    }
    fn toast(&mut self, t: Text) {
        self.toast = Some((t, 3.));
    }
    pub fn focus_lost(&mut self) {
        let was_playing = matches!(self.page, Page::Play | Page::Dialogue);
        if was_playing {
            self.page = Page::Pause;
            self.choice = 0;
            self.photo = false;
        }
        if was_playing || self.settings_dirty {
            self.save();
        }
    }
    #[cfg(not(target_os = "emscripten"))]
    pub fn checkpoint_on_exit(&mut self) {
        if !self.quit
            && (matches!(self.page, Page::Play | Page::Dialogue)
                || self.settings_dirty
                || self.save_error && self.has_save)
        {
            self.save();
        }
    }
    pub fn update(&mut self, dt: f32, c: &mut Controls) {
        self.clock += dt;
        self.saved = (self.saved - dt).max(0.);
        if let Some((_, t)) = &mut self.toast {
            *t -= dt;
            if *t <= 0. {
                self.toast = None;
            }
        }
        self.game.events.clear();
        self.menu_sound = false;
        let attack_down = c.down(B::A);
        if self.page != Page::Play {
            self.menu_held_attack = attack_down;
        } else if !attack_down || c.hit(B::A) {
            self.menu_held_attack = false;
        }
        if self.page == Page::Retreat {
            self.retreat_clock += dt;
            if self.retreat_clock >= RETREAT_HOME_AT && self.game.retreat.is_some() {
                self.game.complete_retreat(&self.world);
                self.camera = Camera::new(self.game.player.pos);
                self.camera.yaw = self.game.player.yaw;
                self.save();
            }
            if self.retreat_clock >= RETREAT_END_AT {
                self.retreat_card = None;
                self.resume();
            }
            return;
        }
        if self.page == Page::Play {
            if c.hit(B::Start) {
                self.page = Page::Pause;
                self.choice = 0;
                self.photo = false;
                self.save();
                return;
            }
            if c.hit(B::Select) {
                let tab = self.game.journal_hint().map_or(1, |(tab, _)| tab);
                self.open_journal_to(tab);
                self.save();
                return;
            }
            if let Some(elapsed) = &mut self.opening_elapsed {
                *elapsed = (*elapsed + dt).min(Camera::OPENING_DURATION);
                self.camera
                    .opening(self.game.player.pos, self.game.player.yaw, *elapsed);
                self.menu_held_attack = attack_down;
                if *elapsed >= Camera::OPENING_DURATION {
                    self.opening_elapsed = None;
                    self.refresh_briefing();
                    self.save();
                }
                return;
            }
            if c.hit(B::R3) {
                self.photo = !self.photo;
            }
            if c.hit(B::L3) {
                self.camera.recenter(self.game.player.yaw);
            }
            let turn = c.camera.x + f32::from(c.down(B::R1)) - f32::from(c.down(B::L1));
            let sharing_meat = self.game.sena_meal_elapsed().is_some();
            if !self.game.final_kill_scene() {
                self.camera.update_at_height(
                    self.game.player.bite_origin.unwrap_or(self.game.player.pos),
                    savanna_pride::world::height(self.game.player.pos) + self.game.player.jump,
                    if sharing_meat {
                        0.
                    } else {
                        turn * self.settings.sensitivity
                    },
                    if sharing_meat {
                        0.
                    } else {
                        c.camera.z * if self.settings.invert_y { -1. } else { 1. }
                    },
                    dt,
                );
            }
            if self.game.final_kill_scene() {
                let prey = self.game.final_chase_target();
                let king = self
                    .game
                    .animals
                    .iter()
                    .find(|a| a.id == 40)
                    .map_or(prey, |king| king.pos);
                self.camera.final_kill(
                    prey,
                    king,
                    self.game.player.pos,
                    self.game.campaign.final_kill_clock,
                    &self.world,
                    self.game.access(),
                );
            } else if let Some(distance) = self.camera.story_distance {
                self.camera
                    .end_final_kill(dt, turn.abs() > 0.05 || c.camera.z.abs() > 0.05);
                self.camera.distance += (distance - self.camera.distance) * (dt * 6.).min(1.);
                if (self.camera.distance - distance).abs() < 0.01 {
                    self.camera.distance = distance;
                    self.camera.story_distance = None;
                }
            }
            let (movement, jump) = c.movement_and_jump(self.camera.yaw, self.game.player.yaw);
            let reaching_grass = self.game.chapter == 16 && self.game.campaign.steps & 1 == 0;
            let raid_checked = self.game.wild.raid_checked;
            self.refresh_briefing();
            self.game.narrative.presentation_paused = self.photo || self.briefing_remaining > 0.;
            if self.current_briefing().is_some() {
                self.briefing_remaining = (self.briefing_remaining - dt).max(0.);
            }
            self.game.update(
                dt,
                Control {
                    movement,
                    attack: attack_down && !self.menu_held_attack,
                    jump,
                    dodge: c.hit(B::B) && !jump,
                    interact: c.hit(B::X),
                    roar: c.hit(B::Y),
                    sprint: c.down(B::R2),
                    stalk: c.down(B::L2),
                },
                &self.world,
            );
            if self.game.sena_meal_elapsed().is_some() {
                self.camera.frame_sena_meal(
                    self.game.player.pos,
                    self.game.pride.pos,
                    self.game.sena_meal_pos(),
                    dt,
                );
            }
            if reaching_grass
                && self.game.campaign.steps & 1 != 0
                && turn.abs() < 0.05
                && c.camera.z.abs() < 0.05
                && !self.photo
            {
                self.camera
                    .recenter((savanna_pride::content::SPRING_BANK - self.game.player.pos).angle());
            }
            self.refresh_briefing();
            if self.game.retreat.is_some() {
                self.start_retreat();
                return;
            }
            self.save_clock += dt;
            let reunion_action = self.game.chapter == 10
                && (c.movement.len() > 0.05
                    || c.camera.len() > 0.05
                    || turn.abs() > 0.05
                    || [B::A, B::B, B::X, B::Y, B::L2, B::R2]
                        .into_iter()
                        .any(|button| c.down(button))
                    || self.game.player.attack > 0.
                    || self.game.player.jump > 0.
                    || self.game.player.jump_prepare > 0.
                    || self.game.player.evade > 0.);
            if !reunion_action && self.maybe_story() {
                self.save();
                return;
            }
            if let Some(id) = self.game.narrative.requested.take() {
                self.open_dialogue(id, Page::Play);
                self.save();
                return;
            }
            if !raid_checked && self.game.wild.raid_checked
                || self.game.save_due && self.save_clock > 3.
                || self.save_clock > 25.
            {
                self.save();
            }
            return;
        }
        self.story_art_only = self.page == Page::Story && c.down(B::L2);
        if self.story_art_only {
            return;
        }
        let story_choice = self.story_choice_active();
        let nav = c.navigate(dt, story_choice);
        if self.page == Page::Journal && self.tab == 1 {
            if self.replays_open && (c.hit(B::B) || c.hit(B::X)) {
                self.replays_open = false;
                self.choice = 0;
                self.menu_sound = true;
                return;
            }
            if c.hit(B::Y) || self.memories_open && c.hit(B::B) {
                if self.memories_open {
                    self.choice = self.journal_story_choice;
                } else {
                    self.journal_story_choice = self.choice;
                    self.choice = 0;
                }
                self.memories_open = !self.memories_open;
                self.replays_open = false;
                self.menu_sound = true;
                return;
            }
            if !self.memories_open && c.hit(B::X) {
                self.replays_open = true;
                self.choice = 0;
                self.menu_sound = true;
                return;
            }
        }
        if self.page == Page::Journal && self.tab == 3 {
            if self.food_book_open {
                if [B::X, B::B, B::Start, B::Select]
                    .into_iter()
                    .any(|b| c.hit(b))
                {
                    self.food_book_open = false;
                    self.menu_sound = true;
                }
                return;
            }
            if let Some(selected) = self.duty_menu {
                let count = self.game.duty_choices(self.choice).count();
                let selected = (selected as i32 + nav).rem_euclid(count as i32) as usize;
                self.duty_menu = Some(selected);
                if c.hit(B::B) || c.hit(B::Start) || c.hit(B::Select) {
                    self.duty_menu = None;
                } else if c.hit(B::A) {
                    if let Some(duty) = self.game.duty_choices(self.choice).nth(selected) {
                        if self.game.assign_duty(self.choice, duty) {
                            self.save();
                            self.toast(
                                self.game
                                    .duty_delay(self.choice, duty)
                                    .unwrap_or(Text("Assignment saved.", "行动安排已保存。")),
                            );
                        } else {
                            self.toast(Text(
                                "Cannot change actions during this story battle.",
                                "主线战斗中不能更改行动。",
                            ));
                        }
                    }
                    self.duty_menu = None;
                }
                self.menu_sound = nav != 0 || self.duty_menu.is_none();
                return;
            }
            if c.hit(B::X) {
                self.food_book_open = true;
                self.menu_sound = true;
                return;
            }
        }
        let count = match self.page {
            Page::Title => 5,
            Page::Pause => PAUSE_OPTIONS.len(),
            Page::Journal => match self.tab {
                0 => 1,
                1 if self.memories_open => self.game.field_memories().len().max(1),
                1 if self.replays_open => self.story_journal_indices().len().max(1),
                1 => 1,
                2 => 3,
                3 => 4,
                _ => 10,
            },
            Page::Settings => 9,
            Page::Confirm => 2,
            Page::Story if self.story_choice_active() => 2,
            _ => 1,
        };
        if nav != 0 {
            let next = self.choice as i32 + nav;
            let choice = if story_choice {
                next.clamp(0, count as i32 - 1) as usize
            } else {
                next.rem_euclid(count as i32) as usize
            };
            self.menu_sound = choice != self.choice;
            self.choice = choice;
        }
        let back = c.hit(B::B) || c.hit(B::Start);
        let ok = c.hit(B::A);
        if ok || back {
            self.menu_sound = true;
        }
        match self.page {
            Page::Title => {
                if ok {
                    match self.choice {
                        0 => {
                            if self.has_save {
                                self.resume();
                            } else {
                                self.new_game();
                            }
                        }
                        1 => {
                            if self.has_save {
                                self.page = Page::Confirm;
                                self.choice = 0;
                            } else {
                                self.new_game();
                            }
                        }
                        2 => {
                            self.page = Page::Guide;
                            self.previous = Page::Title;
                            self.choice = 0;
                        }
                        3 => {
                            self.page = Page::Settings;
                            self.previous = Page::Title;
                            self.choice = 0;
                        }
                        _ => self.quit = true,
                    }
                }
            }
            Page::Pause => {
                if back {
                    self.resume();
                    return;
                }
                if ok {
                    match self.choice {
                        0 => self.resume(),
                        1 => {
                            self.open_journal();
                        }
                        2 => {
                            self.page = Page::Settings;
                            self.previous = Page::Pause;
                            self.choice = 0;
                        }
                        3 => {
                            self.save();
                            if !self.save_error {
                                self.page = Page::Title;
                                self.choice = 0;
                            }
                        }
                        #[cfg(not(target_os = "emscripten"))]
                        4 => {
                            self.save();
                            self.quit = !self.save_error;
                        }
                        _ => {}
                    }
                }
            }
            Page::Journal => {
                if c.hit(B::B)
                    && self.tab == 0
                    && let Some(story) = self.journal_map_return.take()
                {
                    self.tab = 1;
                    self.choice = story;
                    return;
                }
                if back || c.hit(B::Select) {
                    self.resume();
                    return;
                }
                if c.hit(B::L1) || c.hit(B::Left) {
                    self.tab = (self.tab + 4) % 5;
                    self.choice = 0;
                    self.memories_open = false;
                    self.replays_open = false;
                    self.journal_map_return = None;
                    self.menu_sound = true;
                    if self.game.clear_journal_hint(self.tab) {
                        self.save();
                    }
                }
                if c.hit(B::R1) || c.hit(B::Right) {
                    self.tab = (self.tab + 1) % 5;
                    self.choice = 0;
                    self.memories_open = false;
                    self.replays_open = false;
                    self.journal_map_return = None;
                    self.menu_sound = true;
                    if self.game.clear_journal_hint(self.tab) {
                        self.save();
                    }
                }
                if ok {
                    match self.tab {
                        1 if self.memories_open => {
                            if let Some(id) = self.game.memory_dialogue(self.choice) {
                                self.open_dialogue(id, Page::Journal);
                            }
                        }
                        1 if self.replays_open => {
                            if let Some(&index) = self.story_journal_indices().get(self.choice) {
                                self.journal_story_choice = self.choice;
                                self.open_story(index, Page::Journal);
                            }
                        }
                        1 => {
                            self.journal_map_return = Some(self.choice);
                            self.tab = 0;
                            self.choice = 0;
                        }
                        2 => {
                            if self.game.upgrade(self.choice) {
                                self.toast(Text("Your pride grows stronger", "狮群更强大了"));
                            } else {
                                self.toast(Text(
                                    "Level up to earn a growth point",
                                    "升级获得成长点数",
                                ));
                            }
                        }
                        3 if !self.game.final_hunt_active() => {
                            if self.game.hunter_available(self.choice) {
                                self.duty_menu = self
                                    .game
                                    .duty_choices(self.choice)
                                    .position(|d| d == self.game.duty(self.choice))
                                    .or(Some(0));
                            } else {
                                self.toast(Text(
                                    "This member has not joined yet.",
                                    "这位成员还没加入狮群。",
                                ));
                            }
                        }
                        _ => {}
                    }
                    if self.game.save_due {
                        self.save();
                    }
                }
            }
            Page::Settings => {
                if back {
                    self.page = self.previous;
                    self.choice = 0;
                    self.save();
                    return;
                }
                let dir = if c.hit(B::Left) {
                    -1
                } else if ok || c.hit(B::Right) {
                    1
                } else {
                    0
                };
                if dir != 0 {
                    match self.choice {
                        0 => self.settings.zh = !self.settings.zh,
                        1 => self.settings.music = !self.settings.music,
                        2 => self.settings.sound = !self.settings.sound,
                        3 => {
                            self.settings.quality =
                                (self.settings.quality as i32 + dir).rem_euclid(3) as u32
                        }
                        4 => {
                            self.settings.sensitivity =
                                (self.settings.sensitivity + dir as f32 * 0.2).clamp(0.4, 2.4)
                        }
                        5 => self.settings.invert_y = !self.settings.invert_y,
                        6 => {
                            self.settings.difficulty =
                                (self.settings.difficulty as i32 + dir).rem_euclid(3) as u32;
                            self.game.set_difficulty(self.settings.difficulty);
                        }
                        7 => self.settings.hud_controls = !self.settings.hud_controls,
                        _ => self.settings.radar_map = !self.settings.radar_map,
                    }
                    self.settings_dirty = true;
                    self.menu_sound = true;
                }
            }
            Page::Guide => {
                if back || ok {
                    self.page = self.previous;
                    self.choice = 0;
                }
            }
            Page::Confirm => {
                if back || (ok && self.choice == 0) {
                    self.page = Page::Title;
                    self.choice = 0;
                } else if ok {
                    self.new_game();
                }
            }
            Page::Story => {
                let chapter = STORY_SCENES[self.story_scene].chapter;
                if self.story_choice_active() {
                    let shortcut = if chapter == 6 && c.hit(B::X) {
                        Some(0)
                    } else if chapter == 6 && c.hit(B::Y) {
                        Some(1)
                    } else {
                        None
                    };
                    if (ok || shortcut.is_some())
                        && self
                            .game
                            .choose_story_route(chapter, shortcut.unwrap_or(self.choice))
                    {
                        self.game.campaign.scenes_seen |= STORY_SCENES[self.story_scene].bit();
                        self.page = self.story_return;
                        self.save();
                        self.refresh_briefing();
                    }
                } else if back
                    && self.story_return == Page::Play
                    && self.game.story_choice_pending(chapter)
                {
                    self.story_line = STORY_SCENES[self.story_scene].lines.len() - 1;
                    self.choice = 0;
                } else if back
                    || ok && self.story_line + 1 == STORY_SCENES[self.story_scene].lines.len()
                {
                    if self.story_return == Page::Play {
                        self.game
                            .finish_story_scene(&STORY_SCENES[self.story_scene]);
                        self.save();
                    }
                    self.page = self.story_return;
                    if self.page == Page::Journal {
                        self.choice = self.journal_story_choice;
                    }
                } else if ok {
                    self.story_line += 1;
                    self.choice = 0;
                }
            }
            Page::Dialogue => {
                if back {
                    self.page = self.dialogue_return;
                    self.save();
                } else if ok || c.hit(B::X) {
                    if self.dialogue_return == Page::Play {
                        self.game
                            .complete_dialogue_line(self.dialogue_id, self.dialogue_line);
                    }
                    if let Some(line) = self
                        .game
                        .next_dialogue_line(self.dialogue_id, self.dialogue_line + 1)
                    {
                        self.dialogue_line = line;
                    } else {
                        self.page = self.dialogue_return;
                        self.save();
                    }
                }
            }
            Page::Play | Page::Retreat => {}
        }
    }
    fn open_dialogue(&mut self, id: usize, return_to: Page) {
        self.dialogue_id = id;
        let from = if return_to == Page::Play {
            self.game.narrative.next_line
        } else {
            0
        };
        self.dialogue_line = self.game.next_dialogue_line(id, from).unwrap_or(0);
        self.dialogue_return = return_to;
        self.page = Page::Dialogue;
        self.photo = false;
        self.game.narrative.subtitle = None;
    }
    fn open_journal(&mut self) {
        self.open_journal_to(1);
    }
    fn open_journal_to(&mut self, tab: usize) {
        self.page = Page::Journal;
        self.tab = tab;
        self.choice = 0;
        self.memories_open = false;
        self.replays_open = false;
        self.duty_menu = None;
        self.food_book_open = false;
        self.journal_map_return = None;
        self.game.clear_journal_hint(tab);
    }
    pub fn resume(&mut self) {
        if self.game.retreat.is_some() {
            self.start_retreat();
            return;
        }
        self.page = Page::Play;
        if self.opening_elapsed.is_some() {
            return;
        }
        self.refresh_briefing();
        self.maybe_story();
    }
    fn refresh_briefing(&mut self) {
        let current = (self.game.chapter, self.game.chapter_brief().1);
        if self.briefing != Some(current) {
            self.briefing = Some(current);
            self.briefing_remaining = 12.;
        }
    }
    pub fn current_briefing(&self) -> Option<Text> {
        (self.page == Page::Play
            && self.briefing_remaining > 0.
            && !self.photo
            && self.game.combat_hint(&self.world).is_none())
        .then(|| self.game.chapter_brief().1)
    }
    pub fn field_subtitle_visible(&self) -> bool {
        self.page == Page::Play
            && !self.photo
            && self.briefing_remaining == 0.
            && self.game.combat_hint(&self.world).is_none()
            && self.game.subtitle_visible()
    }
    pub fn story_next(&self) -> Text {
        if self.story_return == Page::Play {
            if STORY_SCENES[self.story_scene].chapter == 19 {
                return Text("Return to camp", "返回营地");
            }
            if STORY_SCENES[self.story_scene].chapter == 18
                && let Some(mission) = self.game.food_mission()
            {
                return mission.title;
            }
            self.game.objective_hint()
        } else {
            Text(
                "Story replay · @b@ returns to journal",
                "故事回看 · @b@ 返回旅程日志",
            )
        }
    }
    pub fn story_choice_active(&self) -> bool {
        let scene = &STORY_SCENES[self.story_scene];
        self.page == Page::Story
            && self.story_return == Page::Play
            && self.story_line + 1 == scene.lines.len()
            && self.game.story_choice_pending(scene.chapter)
    }
    pub fn story_replaying(&self) -> bool {
        self.story_return == Page::Journal
    }
    pub fn story_journal_indices(&self) -> Vec<usize> {
        let mut indices: Vec<_> = STORY_SCENES
            .iter()
            .enumerate()
            .filter(|(_, scene)| self.game.story_unlocked(scene))
            .map(|(index, _)| index)
            .collect();
        indices.sort_by_key(|&index| STORY_SCENES[index].chapter);
        indices
    }
    pub fn journey_art_index(&self) -> usize {
        STORY_SCENES
            .iter()
            .enumerate()
            .filter(|(_, scene)| scene.chapter <= self.game.chapter)
            .max_by_key(|(_, scene)| scene.chapter)
            .map_or(0, |(index, _)| index)
    }
    pub fn story_words(&self) -> Text {
        self.game
            .west_threat_story(STORY_SCENES[self.story_scene].chapter, self.story_line)
            .or_else(|| {
                self.game
                    .instinct_story(STORY_SCENES[self.story_scene].chapter, self.story_line)
            })
            .or_else(|| {
                self.game
                    .exploration_story(STORY_SCENES[self.story_scene].chapter, self.story_line)
            })
            .unwrap_or(STORY_SCENES[self.story_scene].lines[self.story_line])
    }
    pub fn story_narration_variant(&self) -> u8 {
        self.game
            .story_narration_variant(STORY_SCENES[self.story_scene].chapter, self.story_line)
    }
    fn start_retreat(&mut self) {
        self.page = Page::Retreat;
        self.retreat_clock = 0.;
        self.retreat_card = self.game.retreat;
        self.photo = false;
        self.toast = None;
        self.save();
    }
    pub fn retreat_darkness(&self) -> f32 {
        if self.page != Page::Retreat {
            return 0.;
        }
        let t = self.retreat_clock;
        ease((t - 0.08) / (RETREAT_BLACK_AT - 0.08))
            * (1. - ease((t - RETREAT_REVEAL_AT) / (RETREAT_END_AT - RETREAT_REVEAL_AT)))
    }
    pub fn collapse(&self) -> f32 {
        if self.page == Page::Retreat && self.game.retreat.is_some() {
            ease(self.retreat_clock / 0.58)
        } else {
            0.
        }
    }
    fn open_story(&mut self, i: usize, return_to: Page) {
        if STORY_SCENES
            .get(i)
            .is_some_and(|s| self.game.story_unlocked(s))
        {
            self.story_scene = i;
            self.story_line = 0;
            self.choice = 0;
            self.story_return = return_to;
            self.page = Page::Story;
        }
    }
    fn maybe_story(&mut self) -> bool {
        if let Some(i) = STORY_SCENES.iter().position(|s| self.game.story_due(s)) {
            self.open_story(i, Page::Play);
            return true;
        }
        false
    }
    fn new_game(&mut self) {
        self.game = Game::new(self.settings.difficulty);
        // The opening meal is the tutorial for healing with shared food, so
        // start with a real wound rather than a full health bar.
        self.game.player.health = self.game.player.max_health() - 28.;
        self.briefing = None;
        self.camera = Camera::new(self.game.player.pos);
        let direction = self.game.objective_pos() - self.game.player.pos;
        if direction.len() > 0.001 {
            self.game.player.yaw = direction.angle();
        }
        self.camera.opening(
            self.game.player.pos,
            self.game.player.yaw,
            Camera::OPENING_DURATION,
        );
        self.opening_elapsed = Some(0.);
        self.has_save = true;
        self.resume();
        self.save();
        self.camera
            .opening(self.game.player.pos, self.game.player.yaw, 0.);
    }
}

#[cfg(all(test, not(target_os = "emscripten")))]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn virtual_gamepad_preserves_logical_pulses_and_stick_values() {
        use gizlet_device_input::{Input, InputConfig, virtual_input::VirtualPadWriter};

        let path =
            std::env::temp_dir().join(format!("savanna-virtual-{}.gzvi", std::process::id()));
        let mut writer = VirtualPadWriter::create(&path).unwrap();
        let config = InputConfig {
            deadzone: [0.9, 0.9],
            ..Default::default()
        };
        let mut input = Input::with_virtual_input(config, Some(path.clone()));
        let mut controls = Controls::default();
        controls.read(&input.read(0.));
        writer
            .publish(0, B::X.bit(), [(0.5, -0.25), (-0.5, 0.25)], [0.; 2], 0)
            .unwrap();
        let frame = input.read(0.016);
        controls.read(&frame);
        assert!(input.is_virtual() && !frame.keyboard_is_gamepad);
        assert!(controls.hit(B::X) && !controls.down(B::Y));
        assert_eq!(controls.movement, V2::new(0.5, -0.25));
        assert_eq!(controls.camera, V2::new(-0.5, 0.25));
        controls.read(&input.read(0.032));
        assert!(!controls.hit(B::X));
        drop(input);
        drop(writer);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn b_jumps_into_the_lions_forward_half_regardless_of_camera_heading() {
        let quarter_turn = std::f32::consts::FRAC_PI_2;
        for (stick, camera, facing, jump) in [
            (V2::new(0., -1.), 0., 0., true),
            (V2::new(0., -0.1), 0., 0., true),
            (V2::new(0.95, -0.31), 0., 0., true),
            (V2::new(-0.95, -0.31), 0., 0., true),
            (V2::new(1., 0.), quarter_turn, 0., true),
            (V2::new(0., -1.), quarter_turn, 0., false),
            (V2::new(0., -1.), 0., std::f32::consts::PI, false),
            (V2::new(0.8, 0.3), 0., 0., false),
            (V2::new(1., 0.), 0., 0., false),
            (V2::new(0., -0.04), 0., 0., false),
            (V2::default(), 0., 0., false),
        ] {
            let mut controls = Controls {
                pressed: B::B.bit(),
                movement: stick,
                ..Default::default()
            };
            assert_eq!(
                controls.movement_and_jump(camera, facing).1,
                jump,
                "stick={stick:?} camera={camera} facing={facing}"
            );
            controls.pressed = 0;
            assert!(
                !controls.movement_and_jump(camera, facing).1,
                "holding movement alone cannot launch"
            );
        }
    }
    #[test]
    fn opening_freezes_action_and_faces_the_first_objective_at_handoff() {
        let mut app = App::load();
        app.path = std::env::temp_dir().join(format!(
            "savanna-opening-{}-journey.json",
            std::process::id()
        ));
        app.new_game();
        let direction = (app.game.objective_pos() - app.game.player.pos).unit();
        assert!(V2::from_angle(app.game.player.yaw).dot(direction) > 0.9999);
        let initial = serde_json::to_value(&app.game).unwrap();
        let mut controls = Controls::default();
        controls.movement = V2::new(1., -1.);
        controls.camera = V2::new(1., 1.);
        controls.held = B::A.bit();
        for _ in 0..44 {
            app.update(0.1, &mut controls);
            assert_eq!(serde_json::to_value(&app.game).unwrap(), initial);
            assert!(app.opening_elapsed.is_some());
        }
        app.update(0.11, &mut controls);
        assert!(app.opening_elapsed.is_none());
        assert_eq!(app.camera.yaw, app.game.player.yaw);
        assert!(V2::from_angle(app.camera.yaw).dot(direction) > 0.9999);
        assert_eq!(app.camera.pitch, Camera::OPENING_PITCH);
        assert_eq!(app.camera.distance, Camera::OPENING_DISTANCE);
        assert_eq!(app.camera.focus, app.game.player.pos);
        assert_eq!(serde_json::to_value(&app.game).unwrap(), initial);
        controls.camera = V2::default();
        let position = app.game.player.pos;
        app.update(0.1, &mut controls);
        assert!(app.game.player.pos.dist(position) > 0.);
        assert_eq!(app.game.player.attack, 0.);
        let _ = fs::remove_file(&app.path);
        let _ = fs::remove_file(app.path.with_extension("backup.json"));
    }

    #[test]
    fn opening_pauses_and_saves_the_handoff_view() {
        let mut app = App::load();
        app.path = std::env::temp_dir().join(format!(
            "savanna-opening-pause-{}-journey.json",
            std::process::id()
        ));
        app.new_game();
        app.update(1., &mut Controls::default());
        app.focus_lost();
        let elapsed = app.opening_elapsed;
        app.update(2., &mut Controls::default());
        assert_eq!(app.opening_elapsed, elapsed);
        let saved = SaveData::load_checkpoint(&app.path).unwrap();
        assert_eq!(saved.view.unwrap().yaw, app.game.player.yaw);
        app.resume();
        assert_eq!(app.page, Page::Play);
        assert_eq!(app.opening_elapsed, elapsed);
        let _ = fs::remove_file(&app.path);
        let _ = fs::remove_file(app.path.with_extension("backup.json"));
    }

    #[test]
    fn difficulty_menu_updates_a_wounded_rival_before_resuming() {
        let mut app = App::load();
        app.game = Game::new(0);
        app.game.chapter = savanna_pride::campaign::BOSS_CHAPTER;
        app.game.update(0.016, Control::default(), &app.world);
        let king = app.game.animals.iter_mut().find(|a| a.id == 40).unwrap();
        king.health = king.max_health * 0.5;
        app.settings.difficulty = 0;
        app.page = Page::Settings;
        app.choice = 6;
        for button in [B::Left, B::Right] {
            let mut controls = Controls {
                pressed: button.bit(),
                ..Default::default()
            };
            app.update(0.016, &mut controls);
            let tier = if button == B::Left { 2 } else { 0 };
            assert_eq!(app.settings.difficulty, tier);
            assert_eq!(app.game.difficulty, tier);
            let king = app.game.animals.iter().find(|a| a.id == 40).unwrap();
            assert_eq!(king.max_health, app.game.rival_max_health());
            assert!((king.health_fraction() - 0.5).abs() < 0.00001);
            assert_eq!(king.rage, if tier == 2 { 1 } else { 0 });
            assert_eq!(app.page, Page::Settings);
            assert!(app.settings_dirty && app.game.save_due);
        }
    }
    #[test]
    fn reunion_keeps_movement_and_camera_until_the_player_stops_for_the_illustration() {
        let mut app = App::load();
        app.game = Game::new(1);
        app.world = World::with_solids(vec![]);
        app.game.chapter = 10;
        app.game.story.chapter = 10;
        app.game.player.pos = DRY_POOL_BANK;
        app.game.pride.recruited = true;
        app.game.campaign.nara_joined = true;
        app.game.campaign.sisters_joined = true;
        app.game.campaign.mainline_hold = 3.2;
        app.game.campaign.scenes_seen = 131071 & !(1 << 7);
        app.game.campaign.food_missions_done = 3;
        app.game.wild.next_event = 600.;
        app.game.animals.clear();
        app.page = Page::Play;
        app.camera = Camera::new(app.game.player.pos);
        let origin = app.game.player.pos;
        let yaw = app.camera.yaw;
        let mut controls = Controls {
            movement: V2::new(0.8, 0.),
            camera: V2::new(0.4, 0.),
            ..Default::default()
        };
        for _ in 0..90 {
            app.update(0.05, &mut controls);
            assert_eq!(app.page, Page::Play);
        }
        assert!(app.game.player.pos.dist(origin) > 3.);
        assert!((app.camera.yaw - yaw).abs() > 0.5);
        assert_eq!(app.game.campaign.mainline_hold, 0.);
        assert!(app.game.story_due(&STORY_SCENES[7]));
        app.update(0.05, &mut Controls::default());
        assert_eq!((app.page, app.story_scene), (Page::Story, 7));
    }

    #[test]
    fn resume_explains_the_current_phase_and_menus_preserve_reading_time() {
        let mut app = App::load();
        app.game = Game::new(1);
        app.game.chapter = 2;
        app.game.campaign.steps = 1;
        app.game.campaign.scenes_seen = u32::from(u16::MAX);
        app.game.animals.clear();
        app.game.player.pos = CAMP;
        app.briefing = None;
        app.resume();
        assert_eq!(app.current_briefing(), Some(app.game.chapter_brief().1));
        let remaining = app.briefing_remaining;
        app.page = Page::Journal;
        app.update(5., &mut Controls::default());
        assert!(app.current_briefing().is_none());
        assert_eq!(app.briefing_remaining, remaining);
        app.resume();
        assert_eq!(app.briefing_remaining, remaining);
        app.photo = true;
        app.update(0.1, &mut Controls::default());
        assert!(app.current_briefing().is_none());
        assert_eq!(app.briefing_remaining, remaining);
        app.photo = false;
        app.update(0.1, &mut Controls::default());
        assert!(app.briefing_remaining < remaining);
        assert!(app.game.narrative.subtitle.is_none());
    }
    #[test]
    fn live_story_points_to_current_action_while_replay_returns_to_journal() {
        let mut app = App::load();
        app.game = Game::new(1);
        app.game.chapter = 3;
        app.story_scene = 1; // The waterhole scene after chapter three.
        app.story_return = Page::Play;
        assert_eq!(app.story_next(), app.game.objective_hint());
        app.story_return = Page::Journal;
        assert!(app.story_next().0.contains("journal"));
        assert_ne!(app.story_next(), app.game.objective_hint());
    }
    #[test]
    fn a_task_conversation_consumes_lines_without_automatic_narration_replaying_them() {
        let mut app = App::load();
        app.game = Game::new(1);
        app.game.chapter = 3;
        app.game.player.pos = LOOKOUT;
        app.game.narrative_chapter(false);
        app.open_dialogue(3, Page::Play);
        let phase = app.game.motion_phase;
        let hunger = app.game.player.hunger;
        let mut controls = Controls {
            pressed: B::A.bit(),
            ..Default::default()
        };
        app.update(0.05, &mut controls);
        assert_eq!(app.dialogue_line, 1);
        assert_eq!(app.game.narrative.next_line, 1);
        app.update(0.05, &mut controls);
        assert_eq!(app.dialogue_line, 2);
        assert_eq!(app.game.narrative.next_line, 2);
        assert!(app.game.narrative.subtitle.is_none());
        assert_eq!(
            (app.game.motion_phase, app.game.player.hunger),
            (phase, hunger)
        );
        app.open_dialogue(3, Page::Journal);
        app.update(0.05, &mut controls);
        assert_eq!(
            app.game.narrative.next_line, 2,
            "journal replay does not consume field lines"
        );
    }
    #[test]
    fn chapter_three_illustration_follows_senas_drink_without_a_menu_requirement() {
        let dir =
            std::env::temp_dir().join(format!("savanna-chapter-three-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        for button in [B::Start, B::Select] {
            let mut app = App::load();
            app.path = dir.join("journey.json");
            app.game = Game::new(1);
            app.has_save = true;
            app.game.chapter = 2;
            app.game.story.chapter = 2;
            app.game.campaign.steps = 1;
            app.game.campaign.scenes_seen = 32767 & !STORY_SCENES[1].bit();
            app.game.player.pos = savanna_pride::content::WATER + V2::new(-9., 0.);
            app.page = Page::Play;
            let mut controls = Controls {
                pressed: button.bit(),
                ..Default::default()
            };
            app.update(0.016, &mut controls);
            assert_eq!(app.game.chapter, 2);
            assert_eq!(app.game.campaign.steps, 1);
            assert_eq!(
                app.page,
                if button == B::Start {
                    Page::Pause
                } else {
                    Page::Journal
                }
            );
            app.resume();
            assert_eq!(app.page, Page::Play);
            app.game.player.pos = savanna_pride::content::WATER + V2::new(-18., 0.);
            controls.pressed = 0;
            app.update(0.016, &mut controls);
            assert_eq!(app.game.chapter, 2);
            app.game.pride.pos = app
                .game
                .water_actor_site(savanna_pride::narrative::FieldRole::Sena)
                .unwrap();
            app.game.pride.speed = 0.;
            for _ in 0..200 {
                app.update(0.016, &mut controls);
                if app.game.chapter == 3 {
                    break;
                }
            }
            assert_eq!(app.game.chapter, 3);
            assert_eq!(
                (app.page, app.story_scene, app.story_line),
                (Page::Story, 1, 0)
            );
            let before = serde_json::to_value(&app.game).unwrap();
            app.update(0.05, &mut controls);
            assert_eq!(serde_json::to_value(&app.game).unwrap(), before);
            controls.pressed = if button == B::Start {
                B::B.bit()
            } else {
                B::A.bit()
            };
            for _ in 0..if button == B::Start {
                1
            } else {
                STORY_SCENES[1].lines.len()
            } {
                app.update(0.016, &mut controls);
            }
            assert_eq!(app.page, Page::Play);
            app.resume();
            assert_eq!(app.page, Page::Play);
            let saved = SaveData::load_checkpoint(&app.path).unwrap().game.unwrap();
            assert_eq!(saved.chapter, 3);
            assert_ne!(saved.campaign.scenes_seen & STORY_SCENES[1].bit(), 0);
        }
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn conversations_freeze_the_world_and_return_to_their_origin() {
        let dir =
            std::env::temp_dir().join(format!("savanna-dialogue-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let mut app = App::load();
        app.path = dir.join("journey.json");
        app.game = Game::new(1);
        app.game.chapter = 4;
        app.has_save = true;
        app.camera.yaw = 1.2;
        for origin in [Page::Play, Page::Journal] {
            app.open_dialogue(3, origin);
            let before = serde_json::to_value(&app.game).unwrap();
            let mut c = Controls {
                pressed: B::X.bit(),
                ..Default::default()
            };
            for line in 0..savanna_pride::narrative::DIALOGUES[3].lines.len() {
                assert_eq!((app.page, app.dialogue_line), (Page::Dialogue, line));
                app.update(0.05, &mut c);
                assert_eq!(serde_json::to_value(&app.game).unwrap(), before);
                assert_eq!(app.camera.yaw, 1.2);
            }
            assert_eq!(app.page, origin);
        }
        app.open_dialogue(3, Page::Play);
        app.focus_lost();
        assert_eq!(app.page, Page::Pause);
        assert!(!app.save_error);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn return_to_camp_stays_in_play_and_out_of_the_illustrated_journal() {
        use savanna_pride::campaign::{Instinct, WaterPact};
        for instinct in [Instinct::Restraint, Instinct::Threat] {
            for pact in [WaterPact::Shared, WaterPact::Separate] {
                for greeted in [0, 8, 12, 14] {
                    let mut app = App::load();
                    app.game = Game::new(1);
                    app.game.chapter = 22;
                    app.game.boss_dead = true;
                    app.game.campaign.instinct = instinct;
                    app.game.campaign.pact = pact;
                    app.game.campaign.nara_joined = true;
                    app.game.campaign.sisters_joined = true;
                    app.game.campaign.return_talks = greeted;
                    app.game.pride.recruited = true;
                    app.game.pride.cub = instinct == Instinct::Restraint;
                    app.game.campaign.scenes_seen = 1 << 13;
                    let saved = SaveData::decode(
                        &serde_json::to_vec(&SaveData {
                            game: Some(app.game),
                            ..Default::default()
                        })
                        .unwrap(),
                    )
                    .unwrap();
                    app.game = saved.game.unwrap();
                    app.page = Page::Play;
                    assert_eq!(app.game.chapter, 22);
                    assert_eq!(app.game.campaign.return_talks, greeted);
                    assert!(!app.maybe_story());
                    assert_eq!(app.page, Page::Play);
                    assert!(
                        app.story_journal_indices()
                            .iter()
                            .all(|&i| STORY_SCENES[i].chapter != 22)
                    );
                }
            }
        }
    }
    #[test]
    fn each_story_node_plays_its_illustration_with_unrelated_scenes_unread() {
        let dir = std::env::temp_dir().join(format!("savanna-story-node-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        for (index, scene) in STORY_SCENES.iter().enumerate() {
            let mut app = App::load();
            app.path = dir.join(format!("{index}.json"));
            app.game = Game::new(1);
            app.game.campaign.hunt_target = savanna_pride::campaign::HuntTarget::Elephant;
            app.game.campaign.pact = savanna_pride::campaign::WaterPact::Shared;
            app.has_save = true;
            app.game.chapter = scene.chapter + usize::from(!scene.before_action());
            if scene.chapter == 10 {
                app.game.chapter = 10;
                app.game.campaign.sisters_joined = true;
                app.game.campaign.mainline_hold = 0.;
            }
            if scene.chapter == 19 {
                app.game.chapter = 19;
                app.game.campaign.steps = 32;
                app.game.campaign.spring_standoff_clock = 1.2;
            }
            let preceding = if scene.chapter == 10 {
                STORY_SCENES.iter().find(|s| s.chapter == 9).unwrap().bit()
            } else if scene.before_action() {
                STORY_SCENES
                    .iter()
                    .filter(|s| !s.before_action() && s.chapter + 1 == scene.chapter)
                    .fold(0, |mask, s| mask | s.bit())
            } else if scene.chapter == 19 {
                STORY_SCENES.iter().find(|s| s.chapter == 18).unwrap().bit()
            } else {
                0
            };
            app.game.campaign.scenes_seen = preceding;
            app.game.campaign.pact = savanna_pride::campaign::WaterPact::Shared;
            app.game.campaign.hunt_target = savanna_pride::campaign::HuntTarget::Elephant;
            app.page = Page::Play;
            assert!(app.maybe_story(), "scene {index}");
            assert_eq!((app.story_scene, app.story_line), (index, 0));
            let mut controls = Controls {
                pressed: B::A.bit(),
                ..Default::default()
            };
            for line in 0..scene.lines.len() {
                assert_eq!((app.story_scene, app.story_line), (index, line));
                app.update(0.016, &mut controls);
            }
            assert_eq!(app.page, Page::Play);
            assert_eq!(app.game.campaign.scenes_seen, preceding | scene.bit());
            if app.maybe_story() {
                let next = &STORY_SCENES[app.story_scene];
                assert!(
                    next.before_action() && next.chapter == app.game.chapter,
                    "queued an unrelated scene after {index}"
                );
                assert_ne!(app.story_scene, index);
                app.game.campaign.scenes_seen |= next.bit();
            }
            app.resume();
            assert_eq!(app.page, Page::Play);
        }
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn cub_rescue_never_unlocks_future_illustrations_and_repairs_premature_read_flags() {
        let dir = std::env::temp_dir().join(format!("savanna-cub-story-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let mut app = App::load();
        app.path = dir.join("journey.json");
        app.game = Game::new(1);
        app.has_save = true;
        app.game.chapter = 6;
        app.game.update(0.016, Control::default(), &app.world);
        app.game.campaign.steps = 1;
        app.game.pride.cub = true;
        app.game.campaign.scenes_seen = 0;
        app.resume();
        assert_eq!((app.page, app.story_scene), (Page::Story, 3));
        let mut controls = Controls {
            pressed: B::A.bit(),
            ..Default::default()
        };
        for _ in 0..4 {
            app.update(0.016, &mut controls);
        }
        controls.pressed = 0;
        for _ in 0..12 {
            app.update(0.016, &mut controls);
            assert_eq!((app.page, app.game.chapter), (Page::Play, 7));
        }
        app.game.campaign.scenes_seen = 32767;
        app.save();
        app.game = SaveData::load_checkpoint(&app.path).unwrap().game.unwrap();
        assert_eq!(app.game.campaign.scenes_seen, 15);
        assert!(!app.game.story_unlocked(&STORY_SCENES[4]));
        app.game.chapter = 8;
        app.resume();
        assert_eq!((app.page, app.story_scene), (Page::Story, 4));
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn illustrated_scenes_finish_and_replay_without_advancing_the_journey() {
        let dir = std::env::temp_dir().join(format!("savanna-story-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let mut app = App::load();
        app.path = dir.join("journey.json");
        app.game = Game::new(1);
        app.has_save = true;
        for (index, scene) in STORY_SCENES.iter().enumerate() {
            app.game = Game::new(1);
            app.game.chapter = scene.chapter + usize::from(!scene.before_action());
            app.game.campaign.pact = savanna_pride::campaign::WaterPact::Shared;
            app.game.campaign.hunt_target = savanna_pride::campaign::HuntTarget::Elephant;
            app.game.campaign.scenes_seen = 0;
            let before = serde_json::to_value(&app.game).unwrap();
            app.open_story(index, Page::Play);
            let mut controls = Controls {
                pressed: B::A.bit(),
                ..Default::default()
            };
            for line in 0..scene.lines.len() {
                assert_eq!((app.page, app.story_line), (Page::Story, line));
                assert_eq!(serde_json::to_value(&app.game).unwrap(), before);
                app.update(0.016, &mut controls);
            }
            assert_eq!(app.page, Page::Play);
            assert_ne!(app.game.campaign.scenes_seen & scene.bit(), 0);
            let saved = SaveData::load_checkpoint(&app.path).unwrap().game.unwrap();
            assert_eq!(saved.chapter, app.game.chapter);
            assert_eq!(saved.campaign.scenes_seen, app.game.campaign.scenes_seen);
            assert_eq!(saved.territories, app.game.territories);
            assert_eq!(saved.pride.stores, app.game.pride.stores);
            assert_eq!(saved.player.points, app.game.player.points);
            let finished = serde_json::to_value(&app.game).unwrap();
            for skip in [false, true] {
                app.open_story(index, Page::Journal);
                for _ in 0..if skip { 1 } else { scene.lines.len() } {
                    controls.pressed = if skip { B::B.bit() } else { B::A.bit() };
                    app.update(0.016, &mut controls);
                }
                assert_eq!(app.page, Page::Journal);
                assert_eq!(serde_json::to_value(&app.game).unwrap(), finished);
            }
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn start_menu_can_exit_only_after_saving_the_current_journey() {
        let dir = std::env::temp_dir().join(format!("savanna-menu-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let blocked = dir.join("blocked");
        fs::write(&blocked, b"file, not a directory").unwrap();
        let mut app = App::load();
        app.path = blocked.join("journey.json");
        app.page = Page::Play;
        app.has_save = true;
        app.game = Game::new(1);
        app.game.player.pos = V2::new(1., 3.);
        let mut c = Controls {
            pressed: B::Start.bit(),
            ..Default::default()
        };
        app.update(0.016, &mut c);
        assert_eq!(app.page, Page::Pause);
        app.choice = PAUSE_OPTIONS.len() - 1;
        c.pressed = B::A.bit();
        app.update(0.016, &mut c);
        assert!(app.save_error && !app.quit);

        app.path = dir.join("journey.json");
        app.update(0.016, &mut c);
        assert!(app.quit && !app.save_error);
        let saved = SaveData::load_checkpoint(&app.path).unwrap();
        assert_eq!(saved.game.unwrap().player.pos, app.game.player.pos);
        fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn system_termination_saves_progress_after_the_last_checkpoint() {
        use std::{
            process::Command,
            thread::sleep,
            time::{Duration, Instant},
        };
        const TEST_DIR: &str = "SAVANNA_NATIVE_EXIT_TEST_DIR";
        let position = V2::new(3., 4.);
        if let Some(dir) = std::env::var_os(TEST_DIR) {
            crate::platform::watch_exit().unwrap();
            let mut app = App::load();
            app.page = Page::Play;
            app.has_save = true;
            app.save();
            assert!(!app.save_error);
            app.game.player.pos = position;
            fs::write(PathBuf::from(dir).join("ready"), []).unwrap();
            let deadline = Instant::now() + Duration::from_secs(4);
            while !crate::platform::exit_requested() {
                assert!(Instant::now() < deadline, "did not receive SIGTERM");
                sleep(Duration::from_millis(10));
            }
            app.checkpoint_on_exit();
            assert!(!app.save_error);
            return;
        }
        let dir = std::env::temp_dir().join(format!("savanna-exit-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "app::tests::system_termination_saves_progress_after_the_last_checkpoint",
            ])
            .env(TEST_DIR, &dir)
            .env("GIZLET_SAVE_DIR", &dir)
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(4);
        while !dir.join("ready").exists() {
            assert!(child.try_wait().unwrap().is_none());
            assert!(Instant::now() < deadline, "child did not enter gameplay");
            sleep(Duration::from_millis(10));
        }
        let path = dir.join("journey.json");
        assert_ne!(
            SaveData::load(&path).unwrap().game.unwrap().player.pos,
            position
        );
        assert_eq!(
            unsafe { libc::kill(child.id() as libc::pid_t, libc::SIGTERM) },
            0
        );
        assert!(child.wait().unwrap().success());
        assert_eq!(
            SaveData::load(&path).unwrap().game.unwrap().player.pos,
            position
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
