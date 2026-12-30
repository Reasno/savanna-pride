use crate::{
    app::{App, Page},
    geometry::{rgb, rgba},
    scene::Camera,
};
use raylib_sys as r;
use savanna_pride::{
    FoodBalance,
    campaign::*,
    content::*,
    game::*,
    math::V2,
    pride::{Duty, HUNTERS},
    wild::{DenState, EncounterKind, RIVAL_DENS},
    world::{self, height},
};
use std::{ffi::CString, path::PathBuf};
const INK: u32 = 0xfff3d6;
const SOFT: u32 = 0xd6d5ba;
const GOLD: u32 = 0xf6cf83;
const EVENT_LILAC: u32 = 0xd9b5ff;
const TEAL: u32 = 0x213a36;
const EDGE: u32 = 0x807b5b;
const GREEN: u32 = 0xb4ce98;
const DANGER: u32 = 0xe08a6a;
const MISSION_WIDTH: f32 = 214.;
const PAPER: u32 = 0xf2e2b9;
const PAPER_INK: u32 = 0x352b1e;
const PAPER_MUTED: u32 = 0x69583e;
const RULE: u32 = 0xcbb895;
const RUST: u32 = 0x884224;
const UMBER: u32 = 0x30271e;
const PAPER_HIGHLIGHT: u32 = 0xe6d7b2;
const TEXT_SIZE_INCREASE: f32 = 2.;

#[derive(serde::Serialize)]
pub(crate) struct ObjectiveMarker {
    world: [f32; 3],
    screen: V2,
    overhead: bool,
    behind: bool,
    distance: f32,
    animal: Option<u32>,
}

pub(crate) fn objective_marker(a: &App, width: f32) -> Option<ObjectiveMarker> {
    let g = &a.game;
    let pos = g.objective()?.0;
    let animal = g.animals.iter().find(|animal| animal.pos.dist(pos) < 0.001);
    let mut world = [pos.x, height(pos) + 0.7, pos.z];
    if let Some(animal) = animal.filter(|animal| animal.alive()) {
        world = crate::model_render::head_anchor(
            &crate::animals::Pose::animal(animal, 2),
            animal.species.model_name(),
        );
    } else if let Some(actor) = g
        .field_actors()
        .iter()
        .find(|actor| actor.pos.dist(pos) < 0.001)
    {
        use savanna_pride::narrative::FieldRole;
        let scale = match actor.role {
            FieldRole::Cub => 0.35,
            FieldRole::Nara | FieldRole::Imani => 0.8,
            FieldRole::Kora => 0.99,
            _ => 0.86,
        };
        let mut pose = crate::animals::Pose::still(actor.pos, actor.yaw, scale);
        pose.phase = actor.phase;
        pose.speed = actor.speed;
        pose.stalk = actor.scrape;
        pose.attack = if actor.scrape && actor.role != FieldRole::Cub {
            (a.clock * 1.6).fract() * 0.25
        } else {
            0.
        };
        if g.campaign.instinct_performance > 0. && actor.role == FieldRole::Nara {
            pose.stalk = true;
            pose.yaw = (CUB + V2::new(1.4, -1.) - pose.pos).angle();
        }
        if actor.role == FieldRole::Sena && g.campaign.instinct_performance > 2.6 {
            pose.attack = 0.3;
        }
        world = crate::model_render::head_anchor(
            &pose,
            if actor.role == FieldRole::Cub {
                "cub"
            } else {
                "lioness"
            },
        );
    } else if let Some((from, to)) = g.story_guide().filter(|(from, _)| from.dist(pos) < 0.001) {
        let mut pose = crate::animals::Pose::still(from, (to - from).angle(), 0.8);
        pose.phase = a.clock * 6.;
        pose.speed = if g.guide_walking() { 4.2 } else { 0. };
        world = crate::model_render::head_anchor(&pose, "lioness");
    } else if g.pride.recruited && g.pride.pos.dist(pos) < 0.001 {
        let mut pose = crate::animals::Pose::still(pos, g.pride.yaw, 0.86);
        pose.phase = g.pride.stride_phase
            + if g.pride.speed < 0.2 {
                a.clock * 0.5
            } else {
                0.
            };
        pose.speed = g.pride.speed;
        pose.attack = g.pride.strike_timer();
        pose.stalk = g.sneaking_to_cub();
        world = crate::model_render::head_anchor(&pose, "lioness");
    } else if let Some((i, companion)) = g
        .pride
        .companions
        .iter()
        .enumerate()
        .find(|(i, companion)| g.hunter_available(i + 1) && companion.pos.dist(pos) < 0.001)
    {
        let mut pose = crate::animals::Pose::still(pos, companion.yaw, Companion::scale(i + 1));
        pose.phase = companion.stride_phase
            + if companion.speed < 0.2 {
                a.clock * 0.5
            } else {
                0.
            };
        pose.speed = companion.speed;
        pose.attack = companion.strike_timer();
        pose.stalk = g.sneaking_to_cub();
        world = crate::model_render::head_anchor(&pose, "lioness");
    }
    Some(project_marker(a, width, pos, world, animal.map(|a| a.id)))
}

fn project_marker(
    a: &App,
    width: f32,
    pos: V2,
    world: [f32; 3],
    animal: Option<u32>,
) -> ObjectiveMarker {
    let (projected, depth) = a.camera.project(world, width);
    let overhead = depth > 0.01
        && (24.0..=width - 24.).contains(&projected.x)
        && (24.0..=375.).contains(&projected.z);
    let mut screen = if overhead {
        projected
    } else {
        let center = V2::new(width * 0.5, 240.);
        let mut direction = projected - center;
        if depth <= 0.01 {
            // Behind-camera targets must never mirror into the forward view.
            direction.z = direction.z.abs().max(80.);
        }
        if direction.len() < 0.001 {
            direction.z = -1.;
        }
        let vertical_room = if direction.z > 0. { 135. } else { 216. };
        let factor = ((width * 0.5 - 24.) / direction.x.abs().max(0.001))
            .min(vertical_room / direction.z.abs().max(0.001));
        center + direction * factor
    };
    if screen.x < 245. && screen.z < 125. {
        screen.z = 125.;
    }
    ObjectiveMarker {
        world,
        screen,
        overhead,
        behind: depth <= 0.01,
        distance: pos.dist(a.game.player.pos),
        animal,
    }
}

pub(crate) fn purple_marker(a: &App, width: f32) -> Option<ObjectiveMarker> {
    let pos = a.game.purple_target()?;
    let world = if let Some(actor) = a.game.wild.rescue_lioness.as_ref().filter(|_| {
        a.game
            .wild
            .encounter
            .as_ref()
            .is_some_and(|e| e.kind == EncounterKind::Rescue)
    }) {
        crate::model_render::head_anchor(
            &crate::animals::Pose::still(actor.pos, actor.yaw, 0.84),
            "lioness",
        )
    } else {
        [pos.x, height(pos) + 2.4, pos.z]
    };
    Some(project_marker(a, width, pos, world, None))
}
pub fn rect(x: f32, y: f32, w: f32, h: f32) -> r::Rectangle {
    r::Rectangle {
        x,
        y,
        width: w,
        height: h,
    }
}
pub fn point(x: f32, y: f32) -> r::Vector2 {
    r::Vector2 { x, y }
}
fn fill(x: f32, y: f32, w: f32, h: f32, c: u32, a: u8) {
    unsafe {
        r::DrawRectangleRec(rect(x, y, w, h), rgba(c, a));
    }
}
fn line(x: f32, y: f32, a: f32, b: f32, c: u32) {
    unsafe {
        r::DrawLineEx(point(x, y), point(a, b), 1., rgb(c));
    }
}
fn dot(x: f32, y: f32, size: f32, c: u32) {
    unsafe {
        r::DrawCircleV(point(x, y), size, rgb(c));
    }
}
fn diamond(x: f32, y: f32, size: f32, c: u32) {
    unsafe {
        r::DrawTriangle(
            point(x, y - size),
            point(x - size, y),
            point(x, y + size),
            rgb(c),
        );
        r::DrawTriangle(
            point(x, y - size),
            point(x, y + size),
            point(x + size, y),
            rgb(c),
        );
    }
}
fn panel(x: f32, y: f32, w: f32, h: f32) {
    fill(x, y, w, h, TEAL, 246);
    unsafe {
        r::DrawRectangleLinesEx(rect(x, y, w, h), 1., rgba(EDGE, 180));
    }
    fill(x, y, w.min(19.), 2., GOLD, 225);
}
fn bar(x: f32, y: f32, w: f32, h: f32, p: f32, c: u32) {
    fill(x, y, w, h, 0x102b2c, 225);
    fill(x + 1., y + 1., (w - 2.) * p.clamp(0., 1.), h - 2., c, 255);
}
pub struct Ui {
    pub hints: crate::input_hints::InputHints,
    latin: r::Font,
    han: r::Font,
    cover: r::Texture2D,
    title_cover: r::Texture2D,
    hud_atlas: r::Texture2D,
    story: Option<(usize, r::Texture2D)>,
    pub width: f32,
    pub zh: bool,
}
impl Ui {
    pub fn new(config: &gizlet_device_input::InputConfig) -> Self {
        let mut chars: Vec<i32> = include!(concat!(env!("OUT_DIR"), "/font_glyphs.rs")).to_vec();
        let system = std::env::var_os("GIZLET_FONT_DIR")
            .map(PathBuf::from)
            .map(|p| p.join("GizletSans-Medium.ttf"))
            .filter(|p| p.is_file());
        let han = system
            .and_then(|p| CString::new(p.as_os_str().as_encoded_bytes()).ok())
            .map(|p| unsafe {
                r::LoadFontEx(p.as_ptr(), 40, chars.as_mut_ptr(), chars.len() as i32)
            })
            .filter(|f| unsafe { r::IsFontValid(*f) })
            .unwrap_or_else(|| load_font(include_bytes!("../assets/savanna-han.ttf"), &chars, 40));
        let latin = load_font(
            include_bytes!("../assets/barlow-condensed.ttf"),
            &(32..127).chain([183, 215, 8212]).collect::<Vec<_>>(),
            96,
        );
        let cover = unsafe {
            let bytes = include_bytes!("../assets/cover.png");
            let mut image =
                r::LoadImageFromMemory(c".png".as_ptr(), bytes.as_ptr(), bytes.len() as i32);
            r::ImageResize(&mut image, 1280, 720);
            let texture = r::LoadTextureFromImage(image);
            r::UnloadImage(image);
            r::SetTextureFilter(texture, r::TextureFilter::TEXTURE_FILTER_BILINEAR as i32);
            texture
        };
        Self {
            hints: crate::input_hints::InputHints::new(config),
            latin,
            han,
            cover,
            title_cover: png_texture(include_bytes!("../assets/title-cover.png")),
            hud_atlas: png_texture(include_bytes!("../assets/hud.png")),
            story: None,
            width: 640.,
            zh: false,
        }
    }
    fn font(&self, s: &str) -> r::Font {
        if s.chars().any(|c| c >= '\u{2e80}') {
            self.han
        } else {
            self.latin
        }
    }
    pub fn txt(&self, s: &str, x: f32, y: f32, size: f32, c: u32) {
        let s = self.hints.render(s);
        if let Ok(s0) = CString::new(s.as_ref()) {
            unsafe {
                r::DrawTextEx(
                    self.font(&s),
                    s0.as_ptr(),
                    point(x, y),
                    size + TEXT_SIZE_INCREASE,
                    0.35,
                    rgb(c),
                );
            }
        }
    }
    fn text(&self, t: Text, x: f32, y: f32, size: f32, c: u32) {
        self.txt(t.get(self.zh), x, y, size, c);
    }
    fn width(&self, s: &str, size: f32) -> f32 {
        let s = self.hints.render(s);
        CString::new(s.as_ref())
            .map(|z| unsafe {
                r::MeasureTextEx(self.font(&s), z.as_ptr(), size + TEXT_SIZE_INCREASE, 0.35).x
            })
            .unwrap_or(0.)
    }
    fn right(&self, s: &str, x: f32, y: f32, size: f32, c: u32) {
        self.txt(s, x - self.width(s, size), y, size, c);
    }
    fn center(&self, s: &str, x: f32, y: f32, size: f32, c: u32) {
        self.txt(s, x - self.width(s, size) * 0.5, y, size, c);
    }
    fn outlined(&self, s: &str, x: f32, y: f32, size: f32, color: u32, edge: u32) {
        for (dx, dy) in [(-1., 0.), (1., 0.), (0., -1.), (0., 1.)] {
            self.txt(s, x + dx, y + dy, size, edge);
        }
        self.txt(s, x, y, size, color);
    }
    fn texture(&self, texture: r::Texture2D, source: r::Rectangle, dest: r::Rectangle) {
        unsafe { r::DrawTexturePro(texture, source, dest, point(0., 0.), 0., rgb(0xffffff)) }
    }
    fn illustration(&self, texture: r::Texture2D, x: f32, y: f32, w: f32, h: f32) {
        let tw = texture.width as f32;
        let th = texture.height as f32;
        let sw = tw.min(th * w / h);
        let sh = th.min(tw * h / w);
        self.texture(
            texture,
            rect((tw - sw) / 2., (th - sh) * 0.46, sw, sh),
            rect(x, y, w, h),
        );
    }
    fn wrapped_lines<'a>(&self, s: &'a str, size: f32, w: f32) -> Vec<std::borrow::Cow<'a, str>> {
        let s = self.hints.render(s);
        if self.width(&s, size) <= w {
            return vec![s];
        }
        let mut lines = Vec::new();
        let mut row = String::new();
        let tokens: Vec<String> = if s.chars().any(|c| c >= '\u{2e80}') {
            s.chars().map(|c| c.to_string()).collect()
        } else {
            s.split_whitespace().map(|s| format!("{s} ")).collect()
        };
        for token in tokens {
            if !row.is_empty() && self.width(&(row.clone() + &token), size) > w {
                lines.push(std::borrow::Cow::Owned(row.trim_end().to_owned()));
                row = String::new();
            }
            row.push_str(&token);
        }
        if !row.is_empty() {
            lines.push(std::borrow::Cow::Owned(row.trim_end().to_owned()));
        }
        lines
    }
    fn wrap(&self, s: &str, x: f32, y: f32, size: f32, w: f32, c: u32) -> f32 {
        let lines = self.wrapped_lines(s, size, w);
        let line_h = (size + TEXT_SIZE_INCREASE) * 1.4;
        for (i, line) in lines.iter().enumerate() {
            self.txt(line, x, y + i as f32 * line_h, size, c);
        }
        y + lines.len() as f32 * line_h
    }
    fn chip(&self, key: &str, label: Text, x: f32, y: f32) -> f32 {
        let w = (self.width(key, 13.) + 12.).max(22.);
        fill(x, y, w, 21., 0x243f3e, 240);
        unsafe {
            r::DrawRectangleLinesEx(rect(x, y, w, 21.), 1., rgba(GOLD, 120));
        }
        self.center(key, x + w * 0.5, y + 2., 13., GOLD);
        self.text(label, x + w + 5., y + 2., 14., INK);
        w + 12. + self.width(label.get(self.zh), 14.)
    }
    fn option(&self, label: Text, value: Option<&str>, x: f32, y: f32, w: f32, active: bool) {
        if active {
            fill(x, y, w, 34., 0x51583d, 245);
            fill(x, y, 3., 34., GOLD, 255);
            diamond(x + 14., y + 17., 3., GOLD);
        }
        self.text(label, x + 25., y + 7., 17., if active { INK } else { SOFT });
        if let Some(value) = value {
            self.right(
                value,
                x + w - 15.,
                y + 8.,
                16.,
                if active { GOLD } else { SOFT },
            );
        }
    }
    pub fn draw(&mut self, app: &App, width: i32, height_px: i32) {
        self.zh = app.settings.zh;
        self.width = width as f32 * 480. / height_px as f32;
        let scale = height_px as f32 / 480.;
        unsafe {
            r::BeginMode2D(r::Camera2D {
                offset: point(0., 0.),
                target: point(0., 0.),
                rotation: 0.,
                zoom: scale,
            });
        }
        let w = self.width;
        match app.page {
            Page::Play => {
                if let Some(elapsed) = app.opening_elapsed {
                    let remaining = crate::scene::Camera::OPENING_DURATION - elapsed;
                    let bars = 32. * (remaining / 0.65).clamp(0., 1.);
                    fill(0., 0., w, bars, 0x000000, 255);
                    fill(0., 480. - bars, w, bars, 0x000000, 255);
                    fill(
                        0.,
                        0.,
                        w,
                        480.,
                        0x000000,
                        ((1. - elapsed / 0.65).clamp(0., 1.) * 255.) as u8,
                    );
                } else if app.game.final_kill_scene() {
                    fill(0., 0., w, 32., 0x000000, 255);
                    fill(0., 448., w, 32., 0x000000, 255);
                    if let Some((_, words)) = app.game.mainline_scene_caption() {
                        let rows = self.wrapped_lines(words.get(self.zh), 19., (w - 96.).min(720.));
                        let top = 438. - rows.len() as f32 * 26.;
                        for (i, line) in rows.iter().enumerate() {
                            self.outlined(
                                line,
                                (w - self.width(line, 19.)) * 0.5,
                                top + i as f32 * 26.,
                                19.,
                                INK,
                                UMBER,
                            );
                        }
                    }
                } else if !app.photo {
                    self.hud(app);
                }
            }
            Page::Title => self.title(app),
            Page::Pause => self.pause(app),
            Page::Journal => self.journal(app),
            Page::Settings => self.settings(app),
            Page::Guide => self.guide(),
            Page::Story => self.story(app),
            Page::Retreat => self.retreat(app),
            Page::Dialogue => self.dialogue(app),
            Page::Confirm => {
                self.cover_background();
                fill(0., 0., w, 480., 0x0d2225, 195);
                let x = (w - 440.) / 2.;
                panel(x, 142., 440., 209.);
                self.text(
                    Text("A NEW JOURNEY", "开启新的旅程"),
                    x + 25.,
                    161.,
                    25.,
                    GOLD,
                );
                self.wrap(
                    Text(
                        "This replaces your saved pride and progress.",
                        "将覆盖当前存档中的狮群和进度。",
                    )
                    .get(self.zh),
                    x + 25.,
                    201.,
                    17.,
                    390.,
                    INK,
                );
                self.option(
                    Text("Keep my journey", "保留当前旅程"),
                    None,
                    x + 20.,
                    252.,
                    400.,
                    app.choice == 0,
                );
                self.option(
                    Text("Start a new pride", "开始新的狮群"),
                    None,
                    x + 20.,
                    292.,
                    400.,
                    app.choice == 1,
                );
            }
        }
        if let Some((text, _)) = app.toast {
            let tw = self.width(text.get(self.zh), 17.) + 40.;
            panel((w - tw) / 2., 402., tw, 35.);
            self.center(text.get(self.zh), w / 2., 410., 17., GOLD);
        }
        if app.save_error && app.page != Page::Retreat {
            panel(w - 267., 8., 255., 28.);
            self.text(
                Text(
                    "Save unavailable · progress stays in memory",
                    "保存失败 · 进度暂存于内存",
                ),
                w - 257.,
                14.,
                13.,
                0xf0ac85,
            );
        }
        unsafe {
            r::EndMode2D();
        }
    }
    fn retreat(&self, app: &App) {
        let darkness = app.retreat_darkness();
        fill(0., 0., self.width, 480., 0x101b19, (darkness * 255.) as u8);
        let Some(result) = app.retreat_card.filter(|_| darkness >= 0.97) else {
            return;
        };
        let (title, subtitle) = match result.cause {
            DefeatCause::Hunger => (
                Text("Hunger took you down", "饥饿倒下"),
                Text(
                    "With no food or fullness left, you collapse and wake at camp.",
                    "食物和饱腹都已耗尽。你倒下，醒来时已回到营地。",
                ),
            ),
            DefeatCause::Combat => (
                Text("Forced to retreat", "负伤撤退"),
                Text(
                    "You collapse in battle and wake at camp.",
                    "你在战斗中倒下，醒来时已回到营地。",
                ),
            ),
        };
        let penalty = match result.meals_lost {
            1 => Text(
                "One meal lost · progress kept",
                "损失一份食物 · 旅程进度保留",
            ),
            2 => Text(
                "Two meals lost · progress kept",
                "损失两份食物 · 旅程进度保留",
            ),
            _ => Text("Journey progress kept", "旅程进度保留"),
        };
        let x = self.width * 0.5;
        diamond(x, 156., 7., GOLD);
        self.center(title.get(self.zh), x, 179., 32., GOLD);
        self.center(subtitle.get(self.zh), x, 233., 18., INK);
        self.center(penalty.get(self.zh), x, 271., 15., SOFT);
    }
    fn cover_background(&self) {
        self.draw_cover(self.cover);
    }
    fn draw_cover(&self, cover: r::Texture2D) {
        let w = self.width;
        let scale = (w / cover.width as f32).max(480. / cover.height as f32);
        let sw = w / scale;
        let sh = 480. / scale;
        unsafe {
            r::DrawTexturePro(
                cover,
                rect(
                    (cover.width as f32 - sw) * 0.5,
                    (cover.height as f32 - sh) * 0.5,
                    sw,
                    sh,
                ),
                rect(0., 0., w, 480.),
                point(0., 0.),
                0.,
                rgb(0xffffff),
            );
        }
    }
    fn title(&self, a: &App) {
        let w = self.width;
        self.draw_cover(self.title_cover);
        unsafe {
            r::DrawRectangleGradientH(
                0,
                0,
                (w * 0.64) as i32,
                480,
                rgba(0x102b2b, 242),
                rgba(0x102b2b, 0),
            );
        }
        if self.zh {
            self.txt("旷野狮群", 31., 75., 53., INK);
            self.txt("SAVANNA PRIDE", 36., 154., 20., GOLD);
        } else {
            self.txt("A SAVANNA ADVENTURE", 35., 34., 15., GOLD);
            self.txt("SAVANNA", 31., 57., 59., INK);
            self.txt("PRIDE", 31., 110., 72., INK);
            self.txt("A home beneath the endless sky.", 36., 190., 18., GOLD);
        }
        let choices = [
            if a.has_save {
                Text("Continue journey", "继续旅程")
            } else {
                Text("Begin the journey", "开始旅程")
            },
            Text("New pride", "新的狮群"),
            Text("Field guide", "旷野指南"),
            Text("Settings", "设置"),
            Text("Leave the savanna", "离开草原"),
        ];
        for (i, s) in choices.iter().enumerate() {
            self.option(*s, None, 31., 241. + i as f32 * 35., 238., a.choice == i);
        }
        self.chip("@a@", Text("Choose", "确认"), 36., 446.);
        self.right(
            concat!("v", env!("CARGO_PKG_VERSION")),
            w - 22.,
            450.,
            13.,
            INK,
        );
    }
    fn status_frame(&self, g: &Game) {
        let p = &g.player;
        let top = 18.;
        let icon = |index: usize, x: f32, y: f32| {
            self.texture(
                self.hud_atlas,
                rect(180., index as f32 * 36., 36., 36.),
                rect(x, y, 16., 16.),
            );
        };
        icon(0, 18., top + 7.);
        icon(1, 18., top + 29.);
        let hp_width = 118. * (p.health / p.max_health()).clamp(0., 1.);
        let hp_color = if p.health / p.max_health() < 0.25 {
            0x8a3e31
        } else {
            0x576a45
        };
        fill(38., top + 6., 120., 21., GOLD, 220);
        fill(39., top + 7., 118., 19., UMBER, 255);
        fill(39., top + 7., hp_width, 19., hp_color, 255);
        let health = format!("{:.0}/{:.0}", p.health, p.max_health());
        self.center(&health, 98., top + 6., 18., INK);
        fill(38., top + 33., 120., 6., UMBER, 225);
        fill(
            39.,
            top + 34.,
            118. * (p.stamina / p.max_stamina()).clamp(0., 1.),
            4.,
            GOLD,
            255,
        );
        let level = format!("LV. {}", p.level);
        let row_y = top + 45.;
        self.outlined(&level, 18., row_y, 18., GOLD, UMBER);
        let mut cursor = 26. + self.width(&level, 18.);
        icon(2, cursor, row_y + 3.);
        let stock = format!("{}/{}", g.pride.stores, g.food_capacity());
        let stock_x = cursor + 20.;
        self.outlined(&stock, stock_x, row_y, 18., GOLD, UMBER);
        cursor = stock_x + self.width(&stock, 18.) + 12.;
        // One status tag by priority: combat > stalking > hungry > full.
        let tag = g.status_tag().map(|tag| match tag {
            StatusTag::Combat => (Text("Combat", "战斗"), DANGER),
            StatusTag::Stalking => (Text("Stalking", "潜行"), GREEN),
            StatusTag::Hungry => (Text("Hungry", "饥饿"), 0xffbd97),
            StatusTag::Full => (Text("Full", "饱腹"), GOLD),
        });
        if let Some((label, color)) = tag {
            self.outlined(label.get(self.zh), cursor, row_y, 18., color, UMBER);
        }
    }
    fn hud(&self, a: &App) {
        let w = self.width;
        let g = &a.game;
        let p = &g.player;
        let rise = if a.settings.hud_controls { 33. } else { 0. };
        self.status_frame(g);
        if a.settings.radar_map {
            self.radar(a, rise);
        }
        let mission_bottom = self.mission(g, Some(g.objective_hint()));
        let marker = objective_marker(a, w);
        self.world_labels(g, &a.camera, marker.as_ref());
        if let Some(marker) = marker {
            self.quest_mark(marker.screen.x, marker.screen.z, 11.);
            let distance = if marker.behind {
                format!(
                    "{}  {:.0}m",
                    Text("Turn", "回身").get(self.zh),
                    marker.distance
                )
            } else {
                format!("{:.0}m", marker.distance)
            };
            let x = marker.screen.x.clamp(52., w - 52.);
            let y = if marker.screen.z >= 330. {
                marker.screen.z - 32.
            } else {
                marker.screen.z + 14.
            };
            if !marker.overhead || marker.distance >= 8. {
                self.outlined(
                    &distance,
                    x - self.width(&distance, 17.) / 2.,
                    y,
                    17.,
                    PAPER_INK,
                    0xf6ebce,
                );
            }
        }
        if let Some(e) = &g.wild.encounter {
            let s = e.seconds.ceil() as u32;
            let top = mission_bottom + 5.;
            let right = w - 15.;
            let guards = g.encounter_alive();
            let distance = g.encounter_pos().unwrap_or(e.pos).dist(p.pos);
            let ready = !e.kind.raid() && guards == 0;
            let title = e.kind.title().get(self.zh);
            let status = if !e.kind.raid() {
                format!("{distance:.0}m")
            } else {
                format!("{}:{:02}", s / 60, s % 60)
            };
            let title_lines = self.wrapped_lines(title, 22., MISSION_WIDTH - 23.);
            let action = g.wild_context().unwrap_or(match e.kind {
                EncounterKind::Rescue if ready => Text("Approach the lioness", "靠近受困雌狮"),
                EncounterKind::Rescue => {
                    Text("Sneak in · @l2@  or  fight", "@l2@ 潜入，或击退鬣狗")
                }
                EncounterKind::Carcass if ready => {
                    Text("Approach the carcass", "靠近猎物 · 最多三份")
                }
                EncounterKind::Carcass => Text("Drive off the scavengers", "击退猎物旁的鬣狗"),
                EncounterKind::Raid => Text("Repel the hyenas", "击退抢食的鬣狗"),
                EncounterKind::LionRaid => Text("Repel the rival pride", "击退来袭狮群"),
            });
            let status_width = self.width(&status, 17.);
            let action_lines =
                self.wrapped_lines(action.get(self.zh), 17., MISSION_WIDTH - 9. - status_width);
            let action_y = top + title_lines.len() as f32 * 25. + 4.;
            self.exclamation(right - 9., top + 9., 8., EVENT_LILAC);
            for (i, line) in title_lines.iter().enumerate() {
                self.outlined(
                    line,
                    right - 24. - self.width(line, 22.),
                    top + i as f32 * 25.,
                    22.,
                    EVENT_LILAC,
                    UMBER,
                );
            }
            for (i, line) in action_lines.iter().enumerate() {
                self.outlined(
                    line,
                    right - 8. - status_width - self.width(line, 17.),
                    action_y + i as f32 * 21.,
                    17.,
                    INK,
                    UMBER,
                );
            }
            self.outlined(
                &status,
                right - status_width,
                action_y + (action_lines.len() - 1) as f32 * 21.,
                17.,
                EVENT_LILAC,
                UMBER,
            );
        } else if let Some(index) = g.wild.active_den {
            let right = w - 15.;
            let top = mission_bottom + 5.;
            self.exclamation(right - 9., top + 9., 8., EVENT_LILAC);
            self.outlined(
                Text("Secure outpost", "据点宣示").get(self.zh),
                right - 24. - self.width(Text("Secure outpost", "据点宣示").get(self.zh), 22.),
                top,
                22.,
                EVENT_LILAC,
                UMBER,
            );
            let action = match g.den_state(index) {
                Some(DenState::Guarded(n)) => format!(
                    "{} {n} · {:.0}m",
                    Text("Guards left", "剩余守卫").get(self.zh),
                    p.pos.dist(g.den_pos(index))
                ),
                _ => format!(
                    "{} · {:.0}m",
                    Text("@y@ · Secure outpost", "@y@ · 宣示据点").get(self.zh),
                    p.pos.dist(g.den_pos(index))
                ),
            };
            for (i, row) in self
                .wrapped_lines(&action, 17., MISSION_WIDTH)
                .iter()
                .enumerate()
            {
                self.outlined(
                    row,
                    right - self.width(row, 17.),
                    top + 29. + i as f32 * 21.,
                    17.,
                    INK,
                    UMBER,
                );
            }
        }
        if let Some(marker) = purple_marker(a, w) {
            self.exclamation(marker.screen.x, marker.screen.z, 8., EVENT_LILAC);
            if !marker.overhead {
                let label = if marker.behind {
                    format!(
                        "{} · {:.0}m",
                        Text("Behind", "身后").get(self.zh),
                        marker.distance
                    )
                } else {
                    format!("{:.0}m", marker.distance)
                };
                self.center(
                    &label,
                    marker.screen.x.clamp(60., w - 60.),
                    marker.screen.z + 12.,
                    14.,
                    EVENT_LILAC,
                );
            }
        }
        let hint = g.combat_hint(&a.world);
        let cue = hint.map(|h| h.cue);
        let context = cue
            .map(|cue| cue.hud_prompt(p.stamina))
            .or_else(|| g.field_hud_prompt(&a.world));
        let color = match cue {
            Some(CombatCue::Dodge | CombatCue::Sidestep) => 0xffbc8c,
            Some(CombatCue::Counter) => GOLD,
            Some(CombatCue::WaitClear) | None => INK,
        };
        let mut subtitle_bottom: f32 = 440. - rise;
        if let Some(context) = context {
            let y = 430. - rise;
            let rows = self.wrapped_lines(context.get(self.zh), 20., (w - 450.).max(175.));
            let line_h = 26.;
            let h = rows.len() as f32 * line_h + 9.;
            let cw = rows.iter().map(|s| self.width(s, 20.)).fold(0., f32::max) + 18.;
            let left = (w - cw) * 0.5;
            subtitle_bottom = subtitle_bottom.min(y + 32. - h - 12.);
            fill(left, y + 32. - h, cw, h, UMBER, 208);
            fill(left, y + 30., cw, 1., color, 220);
            for (i, s) in rows.iter().enumerate() {
                self.center(s, w * 0.5, y + 35. - h + i as f32 * line_h, 20., color);
            }
        }
        if let Some(threat) =
            hint.filter(|h| matches!(h.cue, CombatCue::Dodge | CombatCue::Sidestep))
        {
            self.offscreen_threat(a, threat.source, color);
        }
        if a.settings.hud_controls {
            fill(0., 447., w, 33., UMBER, 215);
            let mut x = 14.;
            for (key, text) in [
                ("@a@", Text("Attack", "攻击")),
                ("@b@", Text("Dodge", "闪避")),
                ("@y@", Text("Roar", "吼叫")),
                ("@r2@", Text("Sprint", "冲刺")),
                ("@select@", Text("Journal", "日志")),
                ("@start@", Text("Menu", "菜单")),
            ] {
                x += self.chip(key, text, x, 453.) + 8.;
            }
        }
        let briefing = g
            .instinct_performance_text()
            .or_else(|| a.current_briefing());
        let field_line = g
            .narrative
            .subtitle
            .as_ref()
            .filter(|_| a.field_subtitle_visible());
        let spoken = (!a.photo)
            .then(|| g.mainline_scene_caption())
            .flatten()
            .map(|(_, words)| words)
            .or(briefing)
            .or_else(|| {
                field_line.map(|subtitle| g.dialogue_words(subtitle.dialogue, subtitle.line))
            });
        let message = spoken.or_else(|| {
            g.notices
                .last()
                .filter(|_| cue.is_none())
                .map(|notice| notice.text)
        });
        if let Some(words) = message {
            let reserve = if a.settings.radar_map { 136. } else { 0. };
            let middle = (w - reserve) * 0.5;
            let size = 19.;
            let line_h = 26.;
            let rows = self.wrapped_lines(words.get(self.zh), size, (w - reserve - 96.).min(720.));
            let y = subtitle_bottom - rows.len() as f32 * line_h;
            for (i, line) in rows.iter().enumerate() {
                self.outlined(
                    line,
                    middle - self.width(line, 19.) * 0.5,
                    y + i as f32 * line_h,
                    size,
                    INK,
                    UMBER,
                );
            }
        }
    }
    fn offscreen_threat(&self, a: &App, from: V2, color: u32) {
        let (screen, depth) = a
            .camera
            .project([from.x, height(from) + 0.8, from.z], self.width);
        if depth > 0.
            && (12. ..self.width - 12.).contains(&screen.x)
            && (12. ..460.).contains(&screen.z)
        {
            return;
        }
        let bearing = (from - a.game.player.pos).unit();
        let forward = V2::from_angle(a.camera.yaw);
        let side = bearing.dot(V2::new(forward.z, -forward.x));
        let front = bearing.dot(forward);
        let (x, y, dx, dy) = if side.abs() > front.abs() {
            let right = side > 0.;
            (
                if right { self.width - 19. } else { 19. },
                230.,
                side.signum(),
                0.,
            )
        } else if front < 0. {
            (self.width / 2. + 98., 411., 0., 1.)
        } else {
            (self.width / 2., 20., 0., -1.)
        };
        // Draw a small chevron, separate from the action prompt.
        for (size, ink) in [(7., UMBER), (5., color)] {
            unsafe {
                r::DrawLineEx(
                    point(x - dx * size - dy * size, y - dy * size + dx * size),
                    point(x + dx * size, y + dy * size),
                    2.,
                    rgb(ink),
                );
                r::DrawLineEx(
                    point(x - dx * size + dy * size, y - dy * size - dx * size),
                    point(x + dx * size, y + dy * size),
                    2.,
                    rgb(ink),
                );
            }
        }
    }
    fn mission(&self, game: &Game, hint: Option<Text>) -> f32 {
        let right = self.width - 15.;
        let top = 14.;
        let Some(chapter) = CHAPTERS.get(game.chapter) else {
            return top;
        };
        let width = MISSION_WIDTH;
        let (done, total) = game.progress();
        let progress = if game.food_mission().is_some() {
            format!("{done}/{total} {}", Text("food", "份").get(self.zh))
        } else {
            format!("{done}/{total}")
        };
        let action_width = width - 9. - self.width(&progress, 17.);
        let title = self.wrapped_lines(
            game.food_mission()
                .map_or(chapter.title, |m| m.title)
                .get(self.zh),
            22.,
            width - 23.,
        );
        let action =
            self.wrapped_lines(hint.unwrap_or(chapter.hint).get(self.zh), 17., action_width);
        let action_y = top + title.len() as f32 * 25. + 4.;
        let bottom = action_y + action.len() as f32 * 21.;
        self.quest_mark(right - 9., top + 9., 8.);
        for (i, line) in title.iter().enumerate() {
            self.outlined(
                line,
                right - 24. - self.width(line, 22.),
                top + i as f32 * 25.,
                22.,
                INK,
                UMBER,
            );
        }
        for (i, line) in action.iter().enumerate() {
            self.outlined(
                line,
                right - 8. - self.width(&progress, 17.) - self.width(line, 17.),
                action_y + i as f32 * 21.,
                17.,
                INK,
                UMBER,
            );
        }
        self.outlined(
            &progress,
            right - self.width(&progress, 17.),
            action_y + (action.len() - 1) as f32 * 21.,
            17.,
            GOLD,
            UMBER,
        );
        bottom
    }
    fn story_art(&mut self, g: &Game, scene: &StoryScene) -> r::Texture2D {
        let idx = if scene.chapter == 12 {
            if g.intruder_kill_species() == Species::Elephant {
                21
            } else {
                6
            }
        } else if g.cub_killed() && scene.chapter == 7 {
            15
        } else if g.cub_killed() && scene.chapter == 23 {
            17
        } else {
            scene.illustration as usize
        };
        if self.story.is_none_or(|c| c.0 != idx) {
            let name = match idx {
                0..=7 | 10..=12 => format!("screenplay/{idx}.png"),
                15 => "screenplay/bereaved-reunion.png".into(),
                17 => "screenplay/bereaved-home.png".into(),
                18 => "screenplay/splitrock-standoff.png".into(),
                19 => "screenplay/west-boundary.png".into(),
                20 => "screenplay/thorn-boundary.png".into(),
                21 => "screenplay/west-slope-elephant.png".into(),
                _ => "screenplay/14.png".into(),
            };
            let bytes = crate::assets::read(&name);
            unsafe {
                if let Some((_, texture)) = self.story.take() {
                    r::UnloadTexture(texture);
                }
            }
            self.story = Some((idx, png_texture(&bytes)));
        }
        self.story.unwrap().1
    }
    fn story(&mut self, a: &App) {
        let w = self.width;
        let scene = &STORY_SCENES[a.story_scene];
        let tex = self.story_art(&a.game, scene);
        let choosing = a.story_choice_active();
        let x = 24.;
        let body_w = w - x * 2.;
        fill(0., 0., w, 480., UMBER, 255);
        let art_w = w.min(480. * tex.width as f32 / tex.height as f32);
        let art_h = art_w * tex.height as f32 / tex.width as f32;
        if a.story_art_only {
            self.texture(
                tex,
                rect(0., 0., tex.width as f32, tex.height as f32),
                rect((w - art_w) * 0.5, (480. - art_h) * 0.5, art_w, art_h),
            );
            return;
        }
        self.illustration(tex, 0., 0., w, 480.);
        unsafe {
            r::DrawRectangleGradientV(0, 0, w as i32, 108, rgba(UMBER, 220), rgba(UMBER, 0));
        }
        self.text(scene.title, x, 18., 25., INK);
        self.right(
            &format!("{}/{}", a.story_line + 1, scene.lines.len()),
            w - x,
            24.,
            16.,
            GOLD,
        );
        let rows = self.wrapped_lines(a.story_words().get(self.zh), 18., body_w);
        let text_bottom = if choosing { 310. } else { 375. };
        let text_y = text_bottom - rows.len() as f32 * 28.;
        let fade_y = (text_y - 54.).max(100.);
        unsafe {
            r::DrawRectangleGradientV(
                0,
                fade_y as i32,
                w as i32,
                72,
                rgba(UMBER, 0),
                rgba(UMBER, 180),
            );
        }
        fill(0., fade_y + 72., w, 480. - fade_y - 72., UMBER, 180);
        let text_end = self.wrap(a.story_words().get(self.zh), x, text_y, 18., body_w, INK);
        if choosing {
            let box_w = (body_w - 12.) / 2.;
            let top = (text_end + 8.).max(322.);
            for (i, (label, effect)) in Game::story_choices(scene.chapter)
                .unwrap()
                .into_iter()
                .enumerate()
            {
                let x = x + i as f32 * (box_w + 12.);
                let selected = a.choice == i;
                let box_h = (433. - top).max(60.);
                fill(
                    x,
                    top,
                    box_w,
                    box_h,
                    if selected { GOLD } else { TEAL },
                    if selected { 255 } else { 225 },
                );
                if selected {
                    unsafe {
                        r::DrawRectangleLinesEx(rect(x, top, box_w, box_h), 2., rgb(INK));
                        r::DrawTriangle(
                            point(x + 13., top + 10.),
                            point(x + 13., top + 24.),
                            point(x + 22., top + 17.),
                            rgb(PAPER_INK),
                        );
                    }
                }
                self.text(
                    label,
                    x + 30.,
                    top + 7.,
                    17.,
                    if selected { PAPER_INK } else { INK },
                );
                self.wrap(
                    effect.get(self.zh),
                    x + 12.,
                    top + 28.,
                    14.,
                    box_w - 24.,
                    if selected { PAPER_INK } else { SOFT },
                );
            }
            self.chip("@a@", Text("Confirm choice", "确认选择"), x, 451.);
            self.right(
                Text("@left@ / @right@ · Choose", "@left@ / @right@ · 选择").get(self.zh),
                w - x,
                455.,
                14.,
                SOFT,
            );
            self.chip("@l2@", Text("View art", "看插画"), w * 0.5 - 40., 451.);
            return;
        }
        if a.story_line + 1 == scene.lines.len() && text_end < 411. {
            let next = if a.story_replaying() {
                a.game.story_choice_result(scene.chapter)
            } else {
                Some(a.story_next())
            };
            if let Some(next) = next {
                let next_rows = self.wrapped_lines(next.get(self.zh), 15., body_w - 25.);
                let next_y = 434. - next_rows.len() as f32 * 18.;
                if next_y >= text_end {
                    self.quest_mark(x + 9., next_y + 8., 8.);
                    for (i, line) in next_rows.iter().enumerate() {
                        self.txt(line, x + 25., next_y + i as f32 * 18., 15., GOLD);
                    }
                }
            }
        }
        self.chip(
            "@a@",
            if a.story_line + 1 == scene.lines.len() {
                Text("Continue", "继续")
            } else {
                Text("Next page", "下一页")
            },
            x,
            451.,
        );
        self.chip("@l2@", Text("View art", "看插画"), w * 0.5 - 40., 451.);
        let back = if a.story_replaying() {
            Text("Back to journey", "返回旅程")
        } else {
            Text("Skip", "跳过")
        };
        self.chip(
            "@b@",
            back,
            w - x - self.width(back.get(self.zh), 14.) - 35.,
            451.,
        );
    }
    fn quest_mark(&self, x: f32, y: f32, radius: f32) {
        self.exclamation(x, y, radius, GOLD);
    }
    fn exclamation(&self, x: f32, y: f32, radius: f32, color: u32) {
        dot(x, y, radius + 2., TEAL);
        dot(x, y, radius, color);
        self.center("!", x, y - radius * 1.04, radius * 1.9, TEAL);
    }
    fn world_labels(&self, g: &Game, c: &Camera, marker: Option<&ObjectiveMarker>) {
        for a in &g.animals {
            if !a.alive() || a.departure.is_some() || a.pos.dist(g.player.pos) > 15. {
                continue;
            }
            if !g.access().contains(a.pos)
                || a.species == Species::Rival && g.chapter < BOSS_CHAPTER
            {
                continue;
            }
            let delta = a.pos - c.focus;
            if delta.dot(V2::from_angle(c.yaw)) < -3. {
                continue;
            }
            let target_marker = marker.filter(|m| m.overhead && m.animal == Some(a.id));
            let p = if let Some(marker) = target_marker {
                point(marker.screen.x, marker.screen.z + 51.)
            } else {
                unsafe {
                    r::GetWorldToScreenEx(
                        crate::geometry::v([a.pos.x, height(a.pos) + 2.8, a.pos.z]),
                        c.raylib(),
                        self.width as i32,
                        480,
                    )
                }
            };
            if p.x < 10.
                || p.x > self.width - 10.
                || (target_marker.is_none() && p.y < 90.)
                || (p.x < 230. && p.y < 112.)
                || p.y > 382.
            {
                continue;
            }
            let sister = savanna_pride::campaign::REUNION_SISTERS
                .iter()
                .position(|&id| id == a.id);
            if sister.is_some() && p.x + 30. > self.width - 15. - MISSION_WIDTH && p.y < 150. {
                continue;
            }
            let max_health = if sister.is_some() {
                a.max_health
            } else {
                a.health_cap()
            };
            if a.health < max_health || g.target == Some(a.id) || a.windup > 0. || a.species.large()
            {
                let label = match (sister, a.species) {
                    _ if THORN_GUARDS.contains(&a.id) => Text("Thorn pride", "荆棘狮群"),
                    _ if (170..=172).contains(&a.id) => Text("Thorn pride", "荆棘狮群"),
                    (Some(_), _) => Text("Unknown lioness", "陌生雌狮"),
                    (_, Species::Giraffe) => Text("Giraffe · Group hunt", "长颈鹿 · 群猎"),
                    (_, Species::Elephant) => Text("Elephant · Group hunt", "大象 · 群猎"),
                    _ => a.species.name(),
                };
                self.center(
                    label.get(self.zh),
                    p.x,
                    p.y - 19.,
                    15.,
                    if a.species.large() { 0xb44424 } else { INK },
                );
                bar(
                    p.x - 27.,
                    p.y,
                    54.,
                    5.,
                    a.health / max_health,
                    if a.species.predator() {
                        0xe59c75
                    } else {
                        GREEN
                    },
                );
            }
        }
    }
    fn pause(&self, a: &App) {
        let w = self.width;
        self.cover_background();
        unsafe {
            r::DrawRectangleGradientH(0, 0, w as i32, 480, rgba(UMBER, 255), rgba(UMBER, 10));
        }
        self.text(Text("Journey paused", "旅程暂停"), 32., 46., 34., INK);
        self.text(REGION_NAMES[region(a.game.player.pos)], 32., 91., 16., GOLD);
        for (i, o) in crate::app::PAUSE_OPTIONS.iter().enumerate() {
            let y = 123. + i as f32 * 45.;
            if a.choice == i {
                fill(32., y, 279., 38., 0x59432b, 230);
                fill(32., y, 3., 38., GOLD, 255);
            }
            self.text(*o, 47., y + 7., 20., if a.choice == i { GOLD } else { INK });
        }
        self.chip("@a@", Text("Confirm", "确认"), 32., 444.);
        self.chip("@start@", Text("Resume", "继续"), 124., 444.);
    }
    fn shell(&self, title: Text, sub: Text) {
        fill(0., 0., self.width, 480., 0x223630, 255);
        fill(0., 0., self.width, 4., 0xb98a52, 255);
        fill(28., 64., 42., 2., GOLD, 255);
        self.text(title, 28., 23., 30., INK);
        self.right(sub.get(self.zh), self.width - 28., 34., 14., SOFT);
        line(28., 66., self.width - 28., 66., EDGE);
    }
    fn paper_shell(&self, title: Text) {
        fill(0., 0., self.width, 480., PAPER, 255);
        fill(0., 0., self.width, 3., RUST, 255);
        unsafe {
            r::DrawCircleLinesV(point(37., 26.), 14., rgb(RUST));
            r::DrawEllipse(37, 22, 9., 3., rgb(RUST));
        }
        line(37., 23., 35., 34., RUST);
        line(29., 34., 44., 34., RUST);
        self.text(title, 61., 12., 25., PAPER_INK);
        line(0., 49., self.width, 49., RULE);
    }
    fn paper_option(&self, label: Text, value: Option<&str>, x: f32, y: f32, w: f32, active: bool) {
        if active {
            fill(x, y, w, 34., PAPER_HIGHLIGHT, 255);
            fill(x, y, 3., 34., RUST, 255);
        }
        self.text(label, x + 11., y + 7., 18., PAPER_INK);
        if let Some(s) = value {
            self.right(
                s,
                x + w - 11.,
                y + 8.,
                16.,
                if active { RUST } else { PAPER_MUTED },
            );
        }
    }
    fn paper_chip(&self, key: &str, label: Text, x: f32, y: f32) -> f32 {
        let key = self.hints.render(key);
        let w = (self.width(&key, 14.) + 9.).max(21.);
        unsafe {
            if key.len() == 1 {
                r::DrawCircleLinesV(point(x + w * 0.5, y + 10.), 10., rgb(RUST));
            } else {
                r::DrawRectangleLinesEx(rect(x, y, w, 20.), 1., rgb(RUST));
            }
        }
        self.center(&key, x + w * 0.5, y + 2., 14., RUST);
        self.text(label, x + w + 6., y + 2., 15., PAPER_INK);
        w + 6. + self.width(label.get(self.zh), 15.)
    }
    fn paper_back(&self, key: &str, label: Text) {
        let w = (self.width(key, 14.) + 9.).max(21.) + 6. + self.width(label.get(self.zh), 15.);
        self.paper_chip(key, label, self.width - 24. - w, 450.);
    }
    fn paper_footer(&self) {
        fill(0., 439., self.width, 41., PAPER, 255);
        line(0., 439., self.width, 439., RULE);
    }
    fn journal(&mut self, a: &App) {
        let w = self.width;
        let g = &a.game;
        self.paper_shell(Text("Field Journal", "旷野日志"));
        let tabs = [
            Text("Atlas", "地图"),
            Text("Journey", "旅程"),
            Text("Growth", "成长"),
            Text("Pride", "狮群"),
            Text("Deeds", "成就"),
        ];
        let tw = (w - 128.) / 5.;
        self.paper_chip("@l1@", Text("", ""), 24., 57.);
        self.paper_chip("@r1@", Text("", ""), w - 49., 57.);
        for (i, t) in tabs.iter().enumerate() {
            let x = 64. + i as f32 * tw;
            if a.tab == i {
                fill(x + tw * 0.24, 86., tw * 0.52, 2., RUST, 255);
            }
            self.center(
                t.get(self.zh),
                x + tw / 2.,
                58.,
                18.,
                if a.tab == i { RUST } else { PAPER_MUTED },
            );
        }
        line(0., 88., w, 88., RULE);
        match a.tab {
            0 => self.atlas(g),
            1 => self.journey(a),
            2 => self.growth(a),
            3 if a.food_book_open => self.food_book(g),
            3 => self.pride(a),
            _ => self.deeds(a),
        }
        self.paper_footer();
        if a.tab == 3 && a.food_book_open {
            self.paper_back("@b@", Text("Back to companions", "返回同伴"));
            return;
        }
        if a.tab == 3 && a.duty_menu.is_some() {
            self.paper_chip("@a@", Text("Confirm", "确认"), 24., 450.);
            self.paper_back("@b@", Text("Cancel", "取消"));
            return;
        }
        if a.tab == 1 {
            if a.replays_open {
                if !a.story_journal_indices().is_empty() {
                    self.paper_chip("@a@", Text("Read", "阅读"), 24., 450.);
                }
                self.paper_back("@b@", Text("Back to journey", "返回旅程"));
                return;
            }
            if a.memories_open {
                if g.memory_dialogue(a.choice).is_some() {
                    self.paper_chip("@a@", Text("Read", "阅读"), 24., 450.);
                }
                self.paper_back("@b@", Text("Back to journey", "返回旅程"));
                return;
            }
            let mut x = 24.;
            for (key, label) in [
                ("@a@", Text("Map", "地图")),
                ("@x@", Text("Stories", "故事回看")),
                ("@y@", Text("Memories", "见闻")),
            ] {
                x += self.paper_chip(key, label, x, 450.) + 18.;
            }
            self.paper_back("@b@", Text("Back", "返回"));
            return;
        } else if a.tab == 2 && g.player.points > 0 && g.player.skills[a.choice] < 5 {
            self.paper_chip(
                "@a@",
                Text("Upgrade · 1 point", "提升能力 · 1 点"),
                24.,
                450.,
            );
        } else if a.tab == 3 {
            let mut x = 24.;
            if !g.final_hunt_active() && g.hunter_available(a.choice) {
                x += self.paper_chip("@a@", Text("Choose action", "选择行动"), x, 450.) + 18.;
            }
            self.paper_chip("@x@", Text("Food ledger", "食物账本"), x, 450.);
        }
        self.paper_back(
            "@b@",
            if a.tab == 0 && a.journal_map_return.is_some() {
                Text("Back to journey", "返回旅程")
            } else {
                Text("Return to wild", "返回旷野")
            },
        );
    }
    fn map_dot(&self, p: V2, x: f32, y: f32, scale: f32, c: u32, radius: f32) {
        diamond(x + p.x * scale, y + p.z * scale, radius, c);
    }
    fn map_patch(&self, center: V2, scale: f32, points: [V2; 4], color: u32, alpha: u8) {
        let mut polygon = points.to_vec();
        for (i, &p) in world::perimeter().iter().enumerate() {
            let edge = world::perimeter()[(i + 1) % world::perimeter().len()] - p;
            let normal = V2::new(edge.z, -edge.x);
            let mut clipped = Vec::new();
            for (j, &a) in polygon.iter().enumerate() {
                let b = polygon[(j + 1) % polygon.len()];
                let da = (a - p).dot(normal);
                let db = (b - p).dot(normal);
                if da <= 0. {
                    clipped.push(a);
                }
                if (da <= 0.) != (db <= 0.) {
                    clipped.push(a + (b - a) * (da / (da - db)));
                }
            }
            polygon = clipped;
            if polygon.len() < 3 {
                return;
            }
        }
        let project = |p: V2| point(center.x + p.x * scale, center.z + p.z * scale);
        for i in 1..polygon.len() - 1 {
            unsafe {
                r::DrawTriangle(
                    project(polygon[0]),
                    project(polygon[i + 1]),
                    project(polygon[i]),
                    rgba(color, alpha),
                );
            }
        }
    }
    fn map_segment(&self, center: V2, scale: f32, a: V2, b: V2, color: u32) {
        let delta = b - a;
        let mut low: f32 = 0.;
        let mut high: f32 = 1.;
        for (i, &p) in world::perimeter().iter().enumerate() {
            let edge = world::perimeter()[(i + 1) % world::perimeter().len()] - p;
            let normal = V2::new(edge.z, -edge.x);
            let gap = (p - a).dot(normal);
            let along = delta.dot(normal);
            if along.abs() < 0.0001 {
                if gap < 0. {
                    return;
                }
            } else if along > 0. {
                high = high.min(gap / along);
            } else {
                low = low.max(gap / along);
            }
            if low > high {
                return;
            }
        }
        let start = center + (a + delta * low) * scale;
        let end = center + (a + delta * high) * scale;
        line(start.x, start.z, end.x, end.z, color);
    }
    fn map_objectives(&self, g: &Game, objective: Option<V2>, center: V2, scale: f32, radius: f32) {
        let project = |pos| center + pos * scale;
        let main = objective.map(project);
        if let Some((_, zebra, bend)) = g.herd_route() {
            let start = project(zebra);
            let finish = project(bend);
            line(start.x, start.z, finish.x, finish.z, GOLD);
            diamond(finish.x, finish.z, 3., GOLD);
        }
        if let Some(target) = g.purple_target() {
            let site = project(target);
            let spacing = radius * 2. + 5.;
            let mut pin = site;
            if let Some(main) = main.filter(|p| p.dist(site) < spacing) {
                // Keep the main objective in place; offset the event toward
                // the map center and draw a leader to its actual location.
                let side = if site.x > center.x { -1. } else { 1. };
                pin.x = main.x + side * spacing;
                line(site.x, site.z, pin.x, pin.z, EVENT_LILAC);
            }
            self.exclamation(pin.x, pin.z, radius, EVENT_LILAC);
        }
        if let Some(main) = main {
            self.quest_mark(main.x, main.z, radius);
        }
    }
    fn map_features(&self, g: &Game, x: f32, y: f32, s: f32, labels: bool) {
        let a = g.access();
        for (i, ridge) in a.ridges().into_iter().enumerate() {
            let Some(ridge) = ridge else {
                continue;
            };
            for pair in ridge.windows(2) {
                let (p, q) = (pair[0], pair[1]);
                let patch = if i == 0 {
                    [
                        p,
                        V2::new(world::PLAY_X, p.z),
                        V2::new(world::PLAY_X, q.z),
                        q,
                    ]
                } else {
                    [
                        V2::new(p.x, world::PLAY_Z_NEG),
                        V2::new(q.x, world::PLAY_Z_NEG),
                        q,
                        p,
                    ]
                };
                self.map_patch(V2::new(x, y), s, patch, 0xaa9371, 100);
            }
        }
        for (p, q) in a.ridge_segments() {
            self.map_segment(V2::new(x, y), s, p, q, 0x8b7350);
        }
        for (i, p) in world::perimeter().iter().enumerate() {
            let next = world::perimeter()[(i + 1) % world::perimeter().len()];
            line(
                x + p.x * s,
                y + p.z * s,
                x + next.x * s,
                y + next.z * s,
                0x8b7350,
            );
        }
        for (i, p) in [WATER, SPRING].into_iter().enumerate() {
            if a.contains(p) && (i == 0 || g.discoveries[4]) {
                dot(
                    x + p.x * s,
                    y + p.z * s,
                    8.,
                    if g.waters() > i as u32 {
                        0x598476
                    } else {
                        0x78998b
                    },
                );
            }
        }
        for (i, d) in RIVAL_DENS.iter().enumerate() {
            let Some(state) = g.den_state(i) else {
                continue;
            };
            let pos = g.den_pos(i);
            let (dx, dy) = (x + pos.x * s, y + pos.z * s);
            let (label, color) = match state {
                DenState::Guarded(_) => (d.name, 0x91462e),
                DenState::Clear => (Text("Unguarded outpost", "据点守卫已退"), 0x69427b),
                DenState::Secured => (Text("Trail secured", "通道已守住"), 0x416b62),
                DenState::Ally => (Text("Thorn allies", "荆棘盟友"), 0x416b62),
            };
            diamond(dx, dy, 7., color);
            if labels {
                let title = label.get(self.zh);
                if let DenState::Guarded(guards) = state {
                    self.center(&format!("{title} · {guards}"), dx, dy + 9., 12., color);
                } else {
                    self.center(title, dx, dy + 9., 12., color);
                }
            }
        }
    }
    fn radar(&self, a: &App, rise: f32) {
        let g = &a.game;
        let size = 124.;
        let x = self.width - size - 12.;
        let y = 480. - rise - size - 12.;
        let center = V2::new(x + size * 0.5, y + size * 0.5);
        let scale = 1.5;
        let origin = center - g.player.pos * scale;
        fill(x, y, size, size, UMBER, 220);
        let pixels = unsafe { r::GetScreenHeight() } as f32 / 480.;
        unsafe {
            r::BeginScissorMode(
                ((x + 1.) * pixels).ceil() as i32,
                ((y + 1.) * pixels).ceil() as i32,
                ((size - 2.) * pixels).floor() as i32,
                ((size - 2.) * pixels).floor() as i32,
            );
        }
        for step in -2..=2 {
            let gap = step as f32 * 24.;
            line(x, center.z + gap, x + size, center.z + gap, 0x514b35);
            line(center.x + gap, y, center.x + gap, y + size, 0x514b35);
        }
        self.map_features(g, origin.x, origin.z, scale, false);
        self.map_dot(CAMP, origin.x, origin.z, scale, INK, 4.);
        for member in 0..HUNTERS.len() {
            if g.hunter_available(member) {
                let pos = if member == 0 {
                    g.pride.pos
                } else {
                    g.pride.companions[member - 1].pos
                };
                self.map_dot(pos, origin.x, origin.z, scale, GREEN, 3.);
            }
        }
        for animal in g.animals.iter().filter(|animal| {
            animal.alive()
                && animal.departure.is_none()
                && g.access().contains(animal.pos)
                && (animal.species != Species::Rival || !g.boss_dead && g.ridge_king_visible())
        }) {
            self.map_dot(
                animal.pos,
                origin.x,
                origin.z,
                scale,
                if animal.species.dangerous() {
                    0xf1a18a
                } else {
                    SOFT
                },
                2.,
            );
        }
        let pin = |pos: V2| {
            let delta = (pos - g.player.pos) * scale;
            let limit = size * 0.5 - 10.;
            center + delta * (limit / delta.x.abs().max(delta.z.abs()).max(limit))
        };
        if let Some(target) = g.purple_target() {
            let pos = pin(target);
            self.exclamation(pos.x, pos.z, 6., EVENT_LILAC);
        }
        if let Some((pos, _)) = g.objective() {
            let pos = pin(pos);
            self.quest_mark(pos.x, pos.z, 7.);
        }
        let forward = V2::from_angle(g.player.yaw);
        let side = V2::new(forward.z, -forward.x);
        let project = |delta: V2| point(center.x + delta.x, center.z + delta.z);
        unsafe {
            r::DrawTriangle(
                project(forward * 7.),
                project(forward * -4. + side * 4.),
                project(forward * -4. - side * 4.),
                rgb(GOLD),
            );
            r::EndScissorMode();
            r::DrawRectangleLinesEx(rect(x, y, size, size), 1., rgb(EDGE));
        }
        self.outlined("N", x + 5., y + 3., 12., INK, UMBER);
    }
    fn atlas(&self, g: &Game) {
        let w = self.width;
        let mw = w - 270.;
        let x = 24.;
        let y = 140.;
        let h = 263.;
        let place = REGION_NAMES[region(g.player.pos)];
        self.text(place, x, 101., 27., PAPER_INK);
        fill(x, y, mw, h, 0xe8d8b0, 255);
        unsafe {
            r::DrawRectangleLinesEx(rect(x, y, mw, h), 1., rgb(RULE));
        }
        for i in 0..(mw / 22.) as i32 {
            for j in 0..11 {
                let px = x + 13. + i as f32 * 22.;
                let py = y + 13. + j as f32 * 22.;
                line(px, py, px + 3., py, 0xc5ad80);
                line(px, py, px, py + 3., 0xc5ad80);
            }
        }
        let scale = ((mw - 28.) / (2. * world::PLAY_X))
            .min((h - 32.) / (world::PLAY_Z_POS - world::PLAY_Z_NEG));
        let cx = x + mw / 2.;
        let cy = y + h / 2.;
        self.map_features(g, cx, cy, scale, true);
        for (i, (p, name)) in DISCOVERIES.into_iter().enumerate() {
            if !g.discoveries[i] || !g.access().contains(p) {
                continue;
            }
            self.map_dot(p, cx, cy, scale, PAPER_MUTED, 3.);
            self.center(
                name.get(self.zh),
                cx + p.x * scale,
                cy + p.z * scale - 18.,
                13.,
                PAPER_INK,
            );
        }
        self.map_dot(CAMP, cx, cy, scale, PAPER_MUTED, 4.);
        self.center(
            Text("Camp", "营地").get(self.zh),
            cx + CAMP.x * scale,
            cy + CAMP.z * scale + 5.,
            13.,
            PAPER_INK,
        );
        for (i, s) in STONES.iter().enumerate() {
            if !g.access().contains(*s) {
                continue;
            }
            self.map_dot(
                *s,
                cx,
                cy,
                scale,
                if g.territories[i] { 0x416b62 } else { 0xb08b4a },
                6.,
            );
        }
        self.map_dot(
            WEST_BOUNDARY,
            cx,
            cy,
            scale,
            if g.chapter > 9 || g.chapter == 9 && g.campaign.steps & 1 != 0 {
                0x416b62
            } else {
                0xb08b4a
            },
            6.,
        );
        for (i, (p, _)) in DISCOVERIES.iter().enumerate() {
            if g.discoveries[i] && g.access().contains(*p) {
                dot(cx + p.x * scale, cy + p.z * scale, 2., 0x416b62);
            }
        }
        for hunter in 0..HUNTERS.len() {
            if g.hunter_available(hunter) && g.duty(hunter) == Duty::Forage {
                let site = if hunter == 0 {
                    g.pride.pos
                } else {
                    g.pride.companions[hunter - 1].pos
                };
                self.map_dot(site, cx, cy, scale, 0x416b62, 4.);
                self.txt(
                    HUNTERS[hunter].get(self.zh),
                    cx + site.x * scale + 5.,
                    cy + site.z * scale + if hunter % 2 == 0 { -15. } else { 4. },
                    12.,
                    PAPER_INK,
                );
            }
        }
        let p = g.player.pos;
        let pos = point(cx + p.x * scale, cy + p.z * scale);
        let f = V2::from_angle(g.player.yaw);
        let side = V2::new(f.z, -f.x);
        let v = |p: V2| point(pos.x + p.x, pos.y + p.z);
        unsafe {
            r::DrawTriangle(
                v(f * 8.),
                v(f * -5. + side * 5.),
                v(f * -5. - side * 5.),
                rgb(PAPER_INK),
            );
        }
        let objective = g.objective().map(|(pos, _)| pos);
        self.map_objectives(g, objective, V2::new(cx, cy), scale, 10.);
        self.txt(
            Text("N", "北").get(self.zh),
            x + mw - 29.,
            y + 9.,
            14.,
            PAPER_MUTED,
        );
        self.text(
            Text(
                "Pointer: you    ·    ! Main objective",
                "箭头：你的位置  ·  ! 主线目标",
            ),
            x,
            412.,
            14.,
            PAPER_MUTED,
        );
        let tx = w - 218.;
        self.text(Text("Next step", "下一步"), tx, 144., 15., RUST);
        let title = g.chapter_brief().0;
        let title_bottom = self.wrap(title.get(self.zh), tx, 171., 21., 184., PAPER_INK);
        let hint = if g.chapter >= CHAPTERS.len()
            && (0..RIVAL_DENS.len())
                .any(|i| matches!(g.den_state(i), Some(DenState::Guarded(_) | DenState::Clear)))
        {
            Text(
                "Clear the guards. Mark the outpost with @y@.",
                "击退守卫，在据点按 @y@ 守住通道。",
            )
        } else {
            g.objective_hint()
        };
        let hint_bottom = self.wrap(
            hint.get(self.zh),
            tx,
            title_bottom + 8.,
            16.,
            184.,
            PAPER_MUTED,
        );
        if g.food_mission().is_some() {
            let (done, total) = g.progress();
            self.txt(
                &format!("{done}/{total} {}", Text("food", "份食物").get(self.zh)),
                tx,
                hint_bottom + 8.,
                16.,
                RUST,
            );
        }
        if g.chapter >= OPEN_NORTH {
            let mut total = 0;
            let mut secured = 0;
            for i in 0..RIVAL_DENS.len() {
                if let Some(state) = g.den_state(i) {
                    total += usize::from(state != DenState::Ally);
                    secured += usize::from(state == DenState::Secured);
                }
            }
            self.txt(
                &format!(
                    "{secured} / {total}  {}",
                    Text("trails secured", "已守通道").get(self.zh),
                ),
                tx,
                310.,
                14.,
                0x416b62,
            );
        }
        self.txt(
            &format!(
                "{} / 3  {}",
                g.territories.iter().filter(|b| **b).count(),
                Text("territories", "领地").get(self.zh)
            ),
            tx,
            340.,
            18.,
            PAPER_INK,
        );
        self.txt(
            &format!(
                "{} / 6  {}",
                g.discoveries.iter().filter(|b| **b).count(),
                Text("landmarks", "地标").get(self.zh)
            ),
            tx,
            369.,
            18.,
            PAPER_INK,
        );
        if let Some(event) = &g.wild.encounter {
            self.exclamation(tx + 7., 409., 7., EVENT_LILAC);
            self.text(event.kind.title(), tx + 22., 401., 14., 0x69427b);
        }
    }
    fn journey(&mut self, a: &App) {
        if a.replays_open {
            self.replays(a);
            return;
        }
        if a.memories_open {
            self.memories(a);
            return;
        }
        let g = &a.game;
        let w = self.width;
        let chapter = CHAPTERS.get(g.chapter);
        let x = 24.;
        let hero = self.story_art(g, &STORY_SCENES[a.journey_art_index()]);
        let image_x = w * 0.39;
        self.illustration(hero, image_x, 89., w - image_x, 224.);
        fill(0., 89., image_x, 224., PAPER, 255);
        unsafe {
            r::DrawRectangleGradientH(image_x as i32, 89, 112, 224, rgb(PAPER), rgba(PAPER, 0));
        }
        if let Some(chapter) = chapter {
            self.txt(
                &format!(
                    "{} {} / {}",
                    Text("Chapter", "章节").get(self.zh),
                    g.chapter + 1,
                    CHAPTERS.len()
                ),
                x,
                112.,
                15.,
                RUST,
            );
            let title = g.food_mission().map_or(chapter.title, |m| m.title);
            self.wrap(title.get(self.zh), x, 140., 27., w * 0.5 - x, PAPER_INK);
        } else {
            self.text(
                Text("Journey complete", "旅程完成"),
                x,
                140.,
                27.,
                PAPER_INK,
            );
        }
        self.text(Text("Next step", "下一步"), x, 324., 14., RUST);
        self.wrap(
            g.objective_hint().get(self.zh),
            x,
            351.,
            19.,
            w - x * 2.,
            PAPER_INK,
        );
    }
    fn replays(&self, a: &App) {
        let unlocked = a.story_journal_indices();
        self.text(Text("Story replay", "故事回看"), 24., 109., 27., PAPER_INK);
        let start = a.choice.saturating_sub(2);
        for (i, &index) in unlocked.iter().enumerate().skip(start).take(6) {
            self.paper_option(
                STORY_SCENES[index].title,
                None,
                24.,
                158. + (i - start) as f32 * 43.,
                self.width - 48.,
                i == a.choice,
            );
        }
        if !unlocked.is_empty() {
            self.right(
                &format!("{} / {}", a.choice + 1, unlocked.len()),
                self.width - 24.,
                118.,
                15.,
                PAPER_MUTED,
            );
        } else {
            self.wrap(
                Text(
                    "Stories appear here as your journey unfolds.",
                    "已读的故事会记录在这里。",
                )
                .get(self.zh),
                24.,
                170.,
                18.,
                self.width - 48.,
                PAPER_MUTED,
            );
        }
    }
    fn memories(&self, a: &App) {
        let memories = a.game.field_memories();
        self.text(
            Text("Field memories", "旷野见闻"),
            24.,
            109.,
            27.,
            PAPER_INK,
        );
        let start = a.choice.saturating_sub(2);
        for (i, (title, _)) in memories.iter().enumerate().skip(start).take(3) {
            self.paper_option(
                *title,
                None,
                34.,
                166. + (i - start) as f32 * 38.,
                self.width - 68.,
                i == a.choice,
            );
        }
        if let Some((_, text)) = memories.get(a.choice) {
            line(34., 277., self.width - 34., 277., RULE);
            self.wrap(
                text.get(self.zh),
                46.,
                293.,
                17.,
                self.width - 92.,
                PAPER_INK,
            );
        } else {
            self.wrap(
                Text(
                    "Conversations and discovered landmarks are recorded here.",
                    "交谈和发现地标后，见闻会记录在这里。",
                )
                .get(self.zh),
                46.,
                175.,
                17.,
                self.width - 92.,
                PAPER_MUTED,
            );
        }
    }
    fn dialogue(&self, a: &App) {
        fill(0., 0., self.width, 480., 0x0d2225, 110);
        let dialogue = &savanna_pride::narrative::DIALOGUES[a.dialogue_id];
        panel(24., 264., self.width - 48., 191.);
        self.text(dialogue.title, 40., 277., 15., SOFT);
        self.right(
            &format!("{} / {}", a.dialogue_line + 1, dialogue.lines.len()),
            self.width - 40.,
            277.,
            15.,
            SOFT,
        );
        self.wrap(
            a.game
                .dialogue_words(a.dialogue_id, a.dialogue_line)
                .get(self.zh),
            40.,
            309.,
            19.,
            self.width - 80.,
            INK,
        );
        self.chip("@a@ / @x@", Text("Continue", "继续"), 40., 424.);
        self.chip("@b@", Text("Close", "关闭"), self.width - 161., 424.);
    }
    fn growth(&self, a: &App) {
        let g = &a.game;
        let w = self.width;
        self.text(Text("Growth", "成长"), 24., 105., 27., PAPER_INK);
        self.right(
            &format!(
                "{} {}",
                g.player.points,
                Text("points to spend", "可用点数").get(self.zh)
            ),
            w - 24.,
            110.,
            17.,
            RUST,
        );
        bar(
            24.,
            145.,
            w - 48.,
            5.,
            g.player.xp as f32 / g.player.next_xp() as f32,
            RUST,
        );
        self.txt(
            &format!(
                "{} {}   ·   {} / {}",
                Text("Level", "等级").get(self.zh),
                g.player.level,
                g.player.xp,
                g.player.next_xp()
            ),
            24.,
            157.,
            14.,
            PAPER_MUTED,
        );
        for (i, (name, desc)) in SKILLS.iter().enumerate() {
            let y = 190. + i as f32 * 64.;
            if a.choice == i {
                fill(24., y, w - 48., 60., PAPER_HIGHLIGHT, 255);
                fill(24., y, 3., 60., RUST, 255);
            }
            self.text(*name, 36., y + 7., 20., PAPER_INK);
            self.text(*desc, 36., y + 34., 15., PAPER_MUTED);
            self.right(
                &format!("{} / 5", g.player.skills[i]),
                w - 36.,
                y + 17.,
                17.,
                RUST,
            );
            line(24., y + 60., w - 24., y + 60., RULE);
        }
    }
    fn pride(&mut self, a: &App) {
        let g = &a.game;
        let w = self.width;
        if g.final_hunt_active() {
            self.text(
                Text("THE PRIDE'S LAST HUNT", "狮群最后的寻猎"),
                34.,
                120.,
                25.,
                PAPER_INK,
            );
            self.wrap(
                Text(
                    "Hyenas stole all the food. Assignments are suspended until the journey ends.",
                    "鬣狗偷走了全部食物。主线结束前，狮群任务暂停。",
                )
                .get(self.zh),
                34.,
                168.,
                18.,
                w - 68.,
                PAPER_MUTED,
            );
            self.text(
                if g.solo_final_battle() {
                    Text(
                        "Four lionesses guard camp. You seek food alone.",
                        "四头雌狮留守营地，你独自寻找食物。",
                    )
                } else if g.chapter >= 22 {
                    Text(
                        "Greet each lioness on the way home.",
                        "归途与每头雌狮蹭颊，随后回家。",
                    )
                } else {
                    Text(
                        "All four lionesses follow you to seek food.",
                        "四头雌狮跟随你寻找食物。",
                    )
                },
                34.,
                255.,
                18.,
                RUST,
            );
            self.text(
                Text(
                    "Companions resume these actions after the final roar.",
                    "在岩顶完成狮吼后，同伴会继续各自的行动。",
                ),
                34.,
                305.,
                18.,
                PAPER_MUTED,
            );
            return;
        }
        let editing = a.duty_menu.and_then(|i| g.duty_choices(a.choice).nth(i));
        let proposed = editing.map(|d| (a.choice, d));
        let paused = g.work_paused() && (0..HUNTERS.len()).any(|i| g.hunter_available(i));
        let x = 24.;
        let left = (w - 68.) * 0.62;
        let right = x + left + 20.;
        let lane = w - x - right;
        let raid = g.raid_chance(proposed);
        let guard = g.duty_holder(Duty::Guard, proposed);
        self.text(
            Text("Companion actions", "同伴行动"),
            x,
            104.,
            27.,
            PAPER_INK,
        );
        self.right(
            &format!(
                "{} / {} {}",
                (0..HUNTERS.len())
                    .filter(|&i| g.hunter_available(i))
                    .count(),
                HUNTERS.len(),
                Text("companions", "位同伴").get(self.zh)
            ),
            w - x,
            113.,
            15.,
            PAPER_MUTED,
        );
        line(right - 10., 146., right - 10., 352., RULE);
        if let Some(&i) = a.story_journal_indices().last() {
            let art = self.story_art(g, &STORY_SCENES[i]);
            self.illustration(art, right, 146., lane, 78.);
        } else {
            self.illustration(self.cover, right, 146., lane, 78.);
        }
        self.text(Text("Food reserves", "食物储备"), right, 235., 15., RUST);
        self.txt(
            &format!("{} / {}", g.pride.stores, g.food_capacity()),
            right,
            256.,
            23.,
            PAPER_INK,
        );
        let guard_name = if paused && guard.is_some() {
            Text("Paused", "暂停")
        } else {
            guard.map_or(Text("None", "暂无"), |i| HUNTERS[i])
        };
        self.txt(
            &format!(
                "{}: {}",
                Duty::Guard.name().get(self.zh),
                guard_name.get(self.zh)
            ),
            right,
            288.,
            16.,
            PAPER_MUTED,
        );
        let current_raid = g.raid_chance(None);
        let risk = if editing.is_some() && current_raid != raid {
            format!("{current_raid}% > {raid}%")
        } else {
            format!("{raid}%")
        };
        self.txt(
            &format!("{}: {risk}", Text("Raid risk", "遇袭概率").get(self.zh)),
            right,
            310.,
            16.,
            PAPER_MUTED,
        );
        if g.wild.encounter.as_ref().is_some_and(|e| e.kind.raid()) {
            self.wrap(
                Text("Raid underway · check the map", "营地遇袭 · 查看地图").get(self.zh),
                right,
                333.,
                14.,
                lane,
                RUST,
            );
        }
        for (i, name) in HUNTERS.into_iter().enumerate() {
            let available = g.hunter_available(i);
            let role = g.duty(i);
            let name = if !available {
                Text("Unknown companion", "尚未结识")
            } else {
                name
            };
            let status = if !available {
                Text("", "")
            } else if g.hunter_on_mission(i) {
                Text("Story action", "主线行动中")
            } else if g.hunter_recovering(i) {
                Text("Recovering", "养伤中")
            } else if paused && matches!(role, Duty::Forage | Duty::Guard) {
                Text("Paused · no food", "缺食暂停")
            } else if role == Duty::Forage && g.pride.stores >= g.food_capacity() {
                Text("Stores full", "库存已满")
            } else {
                role.name()
            };
            let y = 146. + i as f32 * 46.;
            self.paper_option(name, Some(status.get(self.zh)), x, y, left, a.choice == i);
            line(x, y + 37., x + left, y + 37., RULE);
        }
        let details = if !g.hunter_available(a.choice) {
            Text(
                "Meet this companion during the journey.",
                "继续旅程就能结识这位同伴。",
            )
            .get(self.zh)
            .to_owned()
        } else {
            let duty = g.duty(a.choice);
            let effect = g.duty_delay(a.choice, duty).map_or_else(
                || self.duty_effect(g, a.choice, duty, false),
                |reason| reason.get(self.zh).to_owned(),
            );
            format!("{} · {}", duty.name().get(self.zh), effect)
        };
        self.wrap(&details, x, 348., 15., left, PAPER_MUTED);

        if editing.is_some() {
            fill(0., 89., w, 350., UMBER, 95);
            let pop_w = 388.;
            let pop_x = (w - pop_w) * 0.5;
            fill(pop_x, 111., pop_w, 300., PAPER, 255);
            fill(pop_x, 111., pop_w, 3., RUST, 255);
            self.txt(
                &format!(
                    "{} · {}",
                    HUNTERS[a.choice].get(self.zh),
                    Text("Choose action", "选择行动").get(self.zh)
                ),
                pop_x + 16.,
                128.,
                23.,
                PAPER_INK,
            );
            for (i, role) in g.duty_choices(a.choice).enumerate() {
                let effect = self.duty_effect(g, a.choice, role, true);
                let y = 167. + i as f32 * 55.;
                if a.duty_menu == Some(i) {
                    fill(pop_x + 12., y, pop_w - 24., 48., PAPER_HIGHLIGHT, 255);
                    fill(pop_x + 12., y, 3., 48., RUST, 255);
                }
                self.text(role.name(), pop_x + 25., y + 4., 18., PAPER_INK);
                self.wrap(&effect, pop_x + 25., y + 25., 14., pop_w - 43., PAPER_MUTED);
                line(pop_x + 12., y + 49., pop_x + pop_w - 12., y + 49., RULE);
            }
        }
    }
    fn food_book(&self, g: &Game) {
        let width = self.width - 68.;
        self.text(Text("FOOD LEDGER", "食物账本"), 34., 121., 25., GOLD);
        self.right(
            Text("Units: meals", "单位：份").get(self.zh),
            self.width - 34.,
            129.,
            14.,
            SOFT,
        );
        self.food_balance(g.food_balance(), 34., width);
    }
    fn food_balance(&self, day: FoodBalance, x: f32, width: f32) {
        line(x, 159., x + width, 159., RULE);
        let indent = x + 13.;
        let edge = x + width - 13.;
        let title = Text("Food balance", "食物收支");
        self.text(title, indent, 169., 18., RUST);
        let opening = if day.partial {
            Text("Stock when logging began", "开始记账时库存")
        } else {
            Text("Opening stock", "起始库存")
        };
        for (i, (label, count)) in [
            (opening, day.opening as i32),
            (Text("Your hunt", "野外收获"), day.hunted as i32),
            (Text("Solo hunting", "独猎收获"), day.gathered as i32),
            (Text("Gifts", "剧情赠食"), day.gifts as i32),
            (Text("Your meals", "主角进食"), -(day.player_meals as i32)),
            (Text("Pride rations", "狮群进食"), -(day.pride_meals as i32)),
            (
                Text("Shared with neighbors", "支援邻群"),
                -(day.shared as i32),
            ),
            (Text("Food lost", "损失食物"), -(day.lost as i32)),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 198. + i as f32 * 23.;
            let value = if i == 0 || count == 0 {
                count.to_string()
            } else {
                format!("{count:+}")
            };
            self.text(label, indent, y, 15., PAPER_MUTED);
            self.right(
                &value,
                edge,
                y - 1.,
                17.,
                if i == 0 || count == 0 {
                    PAPER_INK
                } else if count > 0 {
                    0x416b62
                } else {
                    RUST
                },
            );
        }
        line(indent, 386., edge, 386., RULE);
        self.text(Text("In store", "当前库存"), indent, 395., 17., PAPER_INK);
        self.right(&day.closing().to_string(), edge, 390., 23., RUST);
    }
    fn duty_effect(&self, g: &Game, hunter: usize, duty: Duty, editing: bool) -> String {
        if editing {
            if let Some(reason) = g.duty_delay(hunter, duty) {
                return reason.get(self.zh).to_owned();
            }
        }
        if editing && duty == Duty::Guard {
            if let Some(previous) = g.duty_holder(duty, None).filter(|&i| i != hunter) {
                return format!(
                    "{} {} · {}",
                    Text("Replace", "接替").get(self.zh),
                    HUNTERS[previous].get(self.zh),
                    self.duty_effect(g, hunter, duty, false)
                );
            }
        }
        if duty == Duty::Forage {
            return Text(
                "Roams · kills become shared food",
                "四处狩猎 · 击杀后存入食物",
            )
            .get(self.zh)
            .to_owned();
        }
        match duty {
            Duty::Hunt => Text("Flanks prey beside you", "随行围猎"),
            Duty::Guard => Text(
                "Watches camp and lowers the risk of raids",
                "在营地警戒 · 降低遇袭概率",
            ),
            Duty::Idle => Text("Rests at camp", "在营地歇息"),
            Duty::Forage => unreachable!(),
        }
        .get(self.zh)
        .to_owned()
    }
    fn deeds(&self, a: &App) {
        let w = self.width;
        let start = a.choice.saturating_sub(4).min(5);
        self.text(
            Text("Marks on the wild", "旷野印记"),
            34.,
            123.,
            23.,
            PAPER_INK,
        );
        self.right(
            &format!(
                "{} / 10",
                a.game.achievements.iter().filter(|b| **b).count()
            ),
            w - 35.,
            130.,
            18.,
            RUST,
        );
        for i in start..(start + 5).min(10) {
            let y = 167. + (i - start) as f32 * 51.;
            let (name, desc) = ACHIEVEMENTS[i];
            self.paper_option(
                name,
                Some(if a.game.achievements[i] {
                    Text("EARNED", "已获得").get(self.zh)
                } else {
                    "·"
                }),
                34.,
                y,
                w - 68.,
                a.choice == i,
            );
            self.text(desc, 45., y + 32., 14., PAPER_MUTED);
        }
    }
    fn settings(&self, a: &App) {
        self.paper_shell(Text("Settings", "游戏设置"));
        let on = Text("On", "开启").get(self.zh);
        let off = Text("Off", "关闭").get(self.zh);
        let quality = [
            Text("Battery", "节能"),
            Text("Balanced", "均衡"),
            Text("Detailed", "精细"),
        ];
        let difficulty = [
            Text("Story", "故事"),
            Text("Adventure", "冒险"),
            Text("Wild", "荒野"),
        ];
        let values = [
            if a.settings.zh {
                "简体中文".into()
            } else {
                "English".into()
            },
            if a.settings.music { on } else { off }.into(),
            if a.settings.sound { on } else { off }.into(),
            quality[a.settings.quality as usize].get(self.zh).into(),
            format!("{:.1}x", a.settings.sensitivity),
            if a.settings.invert_y { on } else { off }.into(),
            difficulty[a.settings.difficulty as usize]
                .get(self.zh)
                .into(),
            if a.settings.hud_controls { on } else { off }.into(),
            if a.settings.radar_map { on } else { off }.into(),
        ];
        let labels = [
            Text("Language", "语言"),
            Text("Music", "音乐"),
            Text("Sound effects", "音效"),
            Text("Visual quality", "画质"),
            Text("Camera sensitivity", "镜头灵敏度"),
            Text("Invert camera vertical", "反转镜头纵向"),
            Text("Difficulty", "难度"),
            Text("Control hints", "底栏操作提示"),
            Text("Radar map", "雷达地图"),
        ];
        for i in 0..labels.len() {
            self.paper_option(
                labels[i],
                Some(&values[i]),
                34.,
                67. + i as f32 * 36.,
                self.width - 68.,
                a.choice == i,
            );
        }
        self.text(
            if a.choice == 8 {
                Text(
                    "Shows a north-up map with nearby animals and objectives.",
                    "右下角显示周边动物和任务方向，上方为北。",
                )
            } else if a.choice == 7 {
                Text(
                    "Shows control hints while exploring and fighting.",
                    "在探索和战斗中显示通用按键。",
                )
            } else if a.choice == 6 {
                Text(
                    "Story: gentler damage. Wild: tougher encounters.",
                    "故事：降低伤害。荒野：更艰难的遭遇。",
                )
            } else {
                Text("", "")
            },
            34.,
            399.,
            14.,
            PAPER_MUTED,
        );
        self.paper_footer();
        self.paper_chip("@a@", Text("Change", "切换"), 24., 450.);
        self.paper_back("@b@", Text("Save & return", "保存并返回"));
    }
    fn guide(&self) {
        self.shell(
            Text("FIELD GUIDE", "旷野指南"),
            Text(
                "EVERY PRIDE BEGINS WITH A HUNT",
                "每个狮群，都从一次狩猎开始",
            ),
        );
        let rows = [
            (
                Text("01  Read the grass", "01  读懂草原"),
                if self.hints.keyboard_active {
                    Text(
                        "Move with @up@/@down@/@left@/@right@ and turn the camera with @l1@/@r1@. Hold @l2@ to stalk from the side or rear. Biting unaware prey deals a critical hit.",
                        "用 @up@/@down@/@left@/@right@ 移动，@l1@/@r1@ 转镜头。按住 @l2@ 从侧后方潜行，趁猎物未察觉时扑咬可造成暴击。",
                    )
                } else {
                    Text(
                        "Left stick moves; right stick or @l1@/@r1@ turns the camera. @l3@ centers it. Hold @l2@ to stalk from the side or rear. Biting unaware prey deals a critical hit.",
                        "左摇杆移动，右摇杆或@l1@/@r1@转镜头，@l3@回正。按住@l2@从侧后方潜行，趁猎物未察觉时扑咬可造成暴击。",
                    )
                },
            ),
            (
                Text("02  Make your move", "02  把握时机"),
                Text(
                    "@a@ bites. Move anywhere ahead of the lion and press @b@ to jump. @b@ dodges sideways or back; with no movement it dodges back. Flank hits deal extra damage.",
                    "@a@扑咬。朝狮头前方任意方向移动时按@b@跳跃。朝侧面或后方按@b@闪避，单按@b@后撤。侧翼受击更疼。",
                ),
            ),
            (
                Text("03  Bring it home", "03  带回家园"),
                Text(
                    "@x@ collects, drinks or eats as prompted. Choose companion actions in the Pride journal.",
                    "@x@ 收集、饮水或进食，以现场提示为准。在狮群页选择同伴的行动。",
                ),
            ),
            (
                Text("04  Leave your mark", "04  留下足迹"),
                Text(
                    "@y@ scares nearby badly wounded animals. Predators that flee count as defeated. The Ridge King is immune. @y@ also calls hunters and claims territory.",
                    "@y@吼退附近无遮挡的重伤动物。食肉敌人退走即算击溃，赤岩之王免疫。@y@也可召集猎手或宣示领地。",
                ),
            ),
        ];
        let mut y = 86.;
        for (title, body) in rows {
            self.text(title, 34., y, 21., GOLD);
            self.wrap(body.get(self.zh), 34., y + 31., 16., self.width - 68., INK);
            y += 85.;
        }
        self.chip("@b@", Text("Return", "返回"), 34., 451.);
    }
}
fn load_font(bytes: &[u8], chars: &[i32], size: i32) -> r::Font {
    unsafe {
        let font = r::LoadFontFromMemory(
            c".ttf".as_ptr(),
            bytes.as_ptr(),
            bytes.len() as i32,
            size,
            chars.as_ptr().cast_mut(),
            chars.len() as i32,
        );
        r::SetTextureFilter(
            font.texture,
            r::TextureFilter::TEXTURE_FILTER_BILINEAR as i32,
        );
        font
    }
}
fn png_texture(bytes: &[u8]) -> r::Texture2D {
    unsafe {
        let img = r::LoadImageFromMemory(c".png".as_ptr(), bytes.as_ptr(), bytes.len() as i32);
        let tex = r::LoadTextureFromImage(img);
        r::UnloadImage(img);
        r::SetTextureFilter(tex, r::TextureFilter::TEXTURE_FILTER_BILINEAR as i32);
        tex
    }
}
impl Drop for Ui {
    fn drop(&mut self) {
        unsafe {
            r::UnloadFont(self.latin);
            r::UnloadFont(self.han);
            r::UnloadTexture(self.cover);
            r::UnloadTexture(self.title_cover);
            r::UnloadTexture(self.hud_atlas);
            if let Some((_, tex)) = self.story {
                r::UnloadTexture(tex);
            }
        }
    }
}
