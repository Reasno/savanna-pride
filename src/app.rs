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
    Text("Eat one food", "吃一份食物"),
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
    pub fn navigate(&mut self, dt: f32) -> i32 {
        let dir = if self.movement.z > 0.4 {
            1
        } else if self.movement.z < -0.4 {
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
    pub duty_menu: Option<usize>,
    pub food_book_open: bool,
    pub retreat_clock: f32,
    pub retreat_card: Option<Retreat>,
    pub memories_open: bool,
    pub dialogue_id: usize,
    pub dialogue_line: usize,
    dialogue_return: Page,
    story_return: Page,
    #[cfg(not(target_os = "emscripten"))]
    path: PathBuf,
    save_clock: f32,
    settings_dirty: bool,
    menu_held_attack: bool,
}
impl App {
    pub fn load() -> Self {
        #[cfg(not(target_os = "emscripten"))]
        let directory = std::env::var_os("GIZLET_SAVE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                std::env::var_os("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from("."))
                    .join(".local/share/savanna-pride")
            });
        #[cfg(not(target_os = "emscripten"))]
        let path = directory.join("journey.json");
        #[cfg(not(target_os = "emscripten"))]
        let result = SaveData::load_checkpoint(&path);
        #[cfg(target_os = "emscripten")]
        let result = crate::platform::load();
        let failed = result.is_err();
        let data = result.unwrap_or_default();
        let has_save = data.game.is_some();
        let game = data.game.unwrap_or_else(Game::default);
        let mut camera = Camera::new(game.player.pos);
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
            duty_menu: None,
            food_book_open: false,
            retreat_clock: 0.,
            retreat_card: None,
            memories_open: false,
            dialogue_id: 0,
            dialogue_line: 0,
            dialogue_return: Page::Play,
            story_return: Page::Play,
            #[cfg(not(target_os = "emscripten"))]
            path,
            save_clock: 0.,
            settings_dirty: false,
            menu_held_attack: false,
        }
    }
    pub fn save(&mut self) {
        let data = SaveData {
            schema: SAVE_SCHEMA,
            settings: self.settings.clone(),
            game: self.has_save.then(|| self.game.clone()),
            view: self.has_save.then_some(SavedView {
                yaw: self.camera.yaw,
                pitch: self.camera.pitch,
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
                self.page = Page::Journal;
                self.choice = 0;
                self.tab = 0;
                self.duty_menu = None;
                self.food_book_open = false;
                self.save();
                return;
            }
            if c.hit(B::R3) {
                self.photo = !self.photo;
            }
            if c.hit(B::L3) {
                self.camera.recenter(self.game.player.yaw);
            }
            let turn = c.camera.x + f32::from(c.down(B::R1)) - f32::from(c.down(B::L1));
            self.camera.update(
                self.game.player.bite_origin.unwrap_or(self.game.player.pos),
                turn * self.settings.sensitivity,
                c.camera.z * if self.settings.invert_y { -1. } else { 1. },
                dt,
            );
            let f = V2::from_angle(self.camera.yaw);
            // The view looks along +f with +Y up: screen-right is f × up.
            let right = V2::new(-f.z, f.x);
            let raid_checked = self.game.wild.raid_checked;
            self.game.update(
                dt,
                Control {
                    movement: right * c.movement.x + f * (-c.movement.z),
                    attack: attack_down && !self.menu_held_attack,
                    jump: c.hit(B::B),
                    interact: c.hit(B::X),
                    roar: c.hit(B::Y),
                    sprint: c.down(B::R2),
                    stalk: c.down(B::L2),
                },
                &self.world,
            );
            if self.game.retreat.is_some() {
                self.start_retreat();
                return;
            }
            self.save_clock += dt;
            if self.maybe_story() {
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
        let nav = c.navigate(dt);
        if self.page == Page::Journal && self.tab == 1 && c.hit(B::X) {
            self.memories_open = !self.memories_open;
            self.choice = 0;
            self.menu_sound = true;
            return;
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
                1 => STORY_SCENES
                    .iter()
                    .take_while(|s| s.chapter <= self.game.chapter)
                    .count()
                    .max(1),
                2 => 3,
                3 => 4,
                _ => 10,
            },
            Page::Settings => 7,
            Page::Confirm => 2,
            _ => 1,
        };
        if nav != 0 {
            self.choice = (self.choice as i32 + nav).rem_euclid(count as i32) as usize;
            self.menu_sound = true;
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
                            self.page = Page::Journal;
                            self.choice = 0;
                            self.tab = 0;
                            self.duty_menu = None;
                            self.food_book_open = false;
                        }
                        2 => {
                            if self.game.eat() {
                                self.toast(Text(
                                    "A meal restores hunger and health",
                                    "已进食，恢复饱食和生命",
                                ));
                                self.save();
                            } else if let Some(notice) = self.game.notices.last() {
                                self.toast(notice.text);
                            }
                        }
                        3 => {
                            self.page = Page::Settings;
                            self.previous = Page::Pause;
                            self.choice = 0;
                        }
                        4 => {
                            self.save();
                            if !self.save_error {
                                self.page = Page::Title;
                                self.choice = 0;
                            }
                        }
                        #[cfg(not(target_os = "emscripten"))]
                        5 => {
                            self.save();
                            self.quit = !self.save_error;
                        }
                        _ => {}
                    }
                }
            }
            Page::Journal => {
                if back || c.hit(B::Select) {
                    self.resume();
                    return;
                }
                if c.hit(B::L1) || c.hit(B::Left) {
                    self.tab = (self.tab + 4) % 5;
                    self.choice = 0;
                    self.menu_sound = true;
                }
                if c.hit(B::R1) || c.hit(B::Right) {
                    self.tab = (self.tab + 1) % 5;
                    self.choice = 0;
                    self.menu_sound = true;
                }
                if ok {
                    match self.tab {
                        1 if self.memories_open => {
                            if let Some(id) = self.game.memory_dialogue(self.choice) {
                                self.open_dialogue(id, Page::Journal);
                            }
                        }
                        1 => self.open_story(self.choice, Page::Journal),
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
                        3 => {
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
                        _ => {
                            self.settings.difficulty =
                                (self.settings.difficulty as i32 + dir).rem_euclid(3) as u32;
                            self.game.difficulty = self.settings.difficulty;
                        }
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
                if back || ok && self.story_line + 1 == STORY_SCENES[self.story_scene].lines.len() {
                    if self.story_return == Page::Play {
                        self.game.campaign.scenes_seen |= STORY_SCENES[self.story_scene].bit();
                        self.save();
                    }
                    self.page = self.story_return;
                } else if ok {
                    self.story_line += 1;
                }
            }
            Page::Dialogue => {
                if back
                    || ok
                        && self.dialogue_line + 1
                            == savanna_pride::narrative::DIALOGUES[self.dialogue_id]
                                .lines
                                .len()
                {
                    self.page = self.dialogue_return;
                    self.save();
                } else if ok || c.hit(B::X) {
                    if self.dialogue_line + 1
                        < savanna_pride::narrative::DIALOGUES[self.dialogue_id]
                            .lines
                            .len()
                    {
                        self.dialogue_line += 1;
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
        self.dialogue_line = 0;
        self.dialogue_return = return_to;
        self.page = Page::Dialogue;
        self.photo = false;
        self.game.narrative.subtitle = None;
    }
    pub fn resume(&mut self) {
        if self.game.retreat.is_some() {
            self.start_retreat();
            return;
        }
        self.page = Page::Play;
        self.maybe_story();
    }
    pub fn story_words(&self) -> Text {
        if self.story_scene == 7 && self.story_line == 3 {
            let id = if self.game.campaign.pact == savanna_pride::campaign::WaterPact::Shared {
                12
            } else {
                13
            };
            savanna_pride::narrative::DIALOGUES[id].lines[1].words
        } else {
            STORY_SCENES[self.story_scene].lines[self.story_line]
        }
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
            .is_some_and(|s| s.chapter <= self.game.chapter)
        {
            self.story_scene = i;
            self.story_line = 0;
            self.story_return = return_to;
            self.page = Page::Story;
        }
    }
    fn maybe_story(&mut self) -> bool {
        if let Some(i) = STORY_SCENES
            .iter()
            .position(|s| s.chapter == self.game.chapter)
        {
            if self.game.campaign.scenes_seen & STORY_SCENES[i].bit() == 0 {
                self.open_story(i, Page::Play);
                return true;
            }
        }
        false
    }
    fn new_game(&mut self) {
        self.game = Game::new(self.settings.difficulty);
        self.camera = Camera::new(self.game.player.pos);
        self.camera.yaw = self.game.player.yaw;
        self.has_save = true;
        self.resume();
        self.save();
    }
}

#[cfg(all(test, not(target_os = "emscripten")))]
mod tests {
    use super::*;
    use std::fs;
    #[test]
    fn conversations_freeze_the_world_and_return_to_their_origin() {
        let dir =
            std::env::temp_dir().join(format!("savanna-dialogue-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let mut app = App::load();
        app.path = dir.join("journey.json");
        app.game = Game::new(1);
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
    fn illustrated_scenes_finish_and_replay_without_advancing_the_journey() {
        let dir = std::env::temp_dir().join(format!("savanna-story-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let mut app = App::load();
        app.path = dir.join("journey.json");
        app.game = Game::new(1);
        app.has_save = true;
        for (index, scene) in STORY_SCENES.iter().enumerate() {
            app.game.chapter = scene.chapter;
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
