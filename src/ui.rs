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
const MISSION_WIDTH: f32 = 214.;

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
        if g.narrative.subtitle.as_ref().is_some_and(|s| {
            savanna_pride::narrative::DIALOGUES[s.dialogue].lines[s.line]
                .speaker
                .0
                == "塞娜"
        }) && pos.dist(g.player.pos) < 12.
            && pose.speed < 0.2
        {
            pose.yaw = (g.player.pos - pos).angle();
        }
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
    if screen.x < 245. && screen.z > 330. {
        screen.z = 330.;
    }
    Some(ObjectiveMarker {
        world,
        screen,
        overhead,
        behind: depth <= 0.01,
        distance: pos.dist(g.player.pos),
        animal: animal.map(|a| a.id),
    })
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
    latin: r::Font,
    han: r::Font,
    cover: r::Texture2D,
    story: Option<(usize, r::Texture2D)>,
    pub width: f32,
    pub zh: bool,
}
impl Ui {
    pub fn new() -> Self {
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
            latin,
            han,
            cover,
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
        if let Ok(s0) = CString::new(s) {
            unsafe {
                r::DrawTextEx(self.font(s), s0.as_ptr(), point(x, y), size, 0.35, rgb(c));
            }
        }
    }
    fn text(&self, t: Text, x: f32, y: f32, size: f32, c: u32) {
        self.txt(t.get(self.zh), x, y, size, c);
    }
    fn width(&self, s: &str, size: f32) -> f32 {
        CString::new(s)
            .map(|z| unsafe { r::MeasureTextEx(self.font(s), z.as_ptr(), size, 0.35).x })
            .unwrap_or(0.)
    }
    fn right(&self, s: &str, x: f32, y: f32, size: f32, c: u32) {
        self.txt(s, x - self.width(s, size), y, size, c);
    }
    fn center(&self, s: &str, x: f32, y: f32, size: f32, c: u32) {
        self.txt(s, x - self.width(s, size) * 0.5, y, size, c);
    }
    fn wrapped_lines<'a>(&self, s: &'a str, size: f32, w: f32) -> Vec<std::borrow::Cow<'a, str>> {
        if self.width(s, size) <= w {
            return vec![std::borrow::Cow::Borrowed(s)];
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
        for (i, line) in lines.iter().enumerate() {
            self.txt(line, x, y + i as f32 * size * 1.4, size, c);
        }
        y + lines.len() as f32 * size * 1.4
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
        let w = self.width;
        let scale = (w / self.cover.width as f32).max(480. / self.cover.height as f32);
        let sw = w / scale;
        let sh = 480. / scale;
        unsafe {
            r::DrawTexturePro(
                self.cover,
                rect(
                    (self.cover.width as f32 - sw) * 0.5,
                    (self.cover.height as f32 - sh) * 0.5,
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
        self.cover_background();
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
        self.txt("A SAVANNA ADVENTURE", 35., 34., 15., GOLD);
        self.txt("SAVANNA", 31., 57., 59., INK);
        self.txt("PRIDE", 31., 110., 72., INK);
        if self.zh {
            self.text(Text("", "狮群 · 旷野之心"), 36., 190., 22., GOLD);
        } else {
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
        self.chip("A", Text("Choose", "确认"), 36., 446.);
        self.right(
            concat!("v", env!("CARGO_PKG_VERSION")),
            w - 22.,
            450.,
            13.,
            INK,
        );
        self.right(
            Text("HUNT · EXPLORE · BELONG", "狩猎 · 探索 · 相伴").get(self.zh),
            w - 25.,
            30.,
            14.,
            INK,
        );
    }
    fn status_frame(&self, g: &Game) {
        let p = &g.player;
        fill(14., 351., 215., 59., TEAL, 228);
        let bronze = 0xa18455;
        let bronze_light = 0xc4aa72;
        fill(51., 355., 173., 19., bronze, 255);
        fill(52., 356., 171., 17., bronze_light, 150);
        let hp_width = 169. * (p.health / p.max_health()).clamp(0., 1.);
        let hp_color = if p.health / p.max_health() < 0.25 {
            0x985044
        } else {
            0x4b8150
        };
        fill(53., 357., hp_width, 15., hp_color, 255);
        fill(53., 357., hp_width, 3., 0xcde0b1, 45);
        fill(53., 370., hp_width, 2., 0x071e12, 65);
        let health = format!("{:.0} / {:.0}", p.health, p.max_health());
        self.center(&health, 138., 357., 14., 0x0d1712);
        self.center(&health, 137., 356., 14., INK);
        fill(51., 376., 173., 8., bronze, 255);
        fill(52., 377., 171., 6., bronze_light, 150);
        let stamina_width = 169. * (p.stamina / p.max_stamina()).clamp(0., 1.);
        fill(53., 378., stamina_width, 4., 0xc7a461, 255);
        fill(53., 378., stamina_width, 1., 0xf1d59c, 255);
        line(51., 385., 224., 385., 0x60553a);

        dot(32., 369., 17., bronze);
        dot(32., 369., 15., bronze_light);
        dot(32., 369., 13., 0x69815b);
        self.center(&p.level.to_string(), 33., 360., 19., 0x0b1711);
        self.center(&p.level.to_string(), 32., 359., 19., GOLD);

        self.text(Text("Food", "食物"), 19., 391., 14., SOFT);
        let stock = format!("{}/{}", g.pride.stores, g.food_capacity());
        let stock_x = 24. + self.width(Text("Food", "食物").get(self.zh), 14.);
        self.txt(
            &stock,
            stock_x,
            389.,
            18.,
            if g.work_paused() && g.pride.recruited && g.chapter != 3 {
                0xf0ac85
            } else {
                GOLD
            },
        );
        let hunger_x = 96f32.max(stock_x + self.width(&stock, 18.) + 10.);
        let hunger_label = Text("Fullness", "饱腹").get(self.zh);
        self.txt(hunger_label, hunger_x, 391., 14., SOFT);
        let hunger_bar_x = hunger_x + self.width(hunger_label, 14.) + 6.;
        let hunger_width = (221. - hunger_bar_x).max(10.);
        fill(hunger_bar_x, 394., hunger_width, 7., 0x665b40, 255);
        bar(
            hunger_bar_x + 1.,
            395.,
            hunger_width - 2.,
            5.,
            p.hunger / 100.,
            if p.hunger < 25. { 0xee935e } else { 0xb5a375 },
        );
    }
    fn hud(&self, a: &App) {
        let w = self.width;
        let g = &a.game;
        let p = &g.player;
        self.status_frame(g);
        let region_name = REGION_NAMES[region(p.pos)].get(self.zh);
        let region_width = self.width(region_name, 16.) + 14.;
        fill(w - 14. - region_width, 2., region_width, 21., TEAL, 223);
        self.right(region_name, w - 19., 5., 16., INK);
        if a.saved > 0. {
            self.text(Text("Journey saved", "旅程已保存"), 19., 7., 12., SOFT);
        }
        let objective = g.objective();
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
            let label_width = self.width(&distance, 15.) + 7.;
            fill(x - label_width * 0.5, y, label_width, 17., TEAL, 225);
            self.center(&distance, x, y, 15., GOLD);
        }
        self.radar(g, objective.map(|(pos, _)| pos));
        if let Some(i) = g.danger_den() {
            if let Some(DenState::Guarded(guards)) = g.den_state(i) {
                self.txt(
                    &format!(
                        "{} · {} {guards}",
                        RIVAL_DENS[i].name.get(self.zh),
                        Text("guards:", "守卫").get(self.zh)
                    ),
                    18.,
                    207.,
                    14.,
                    0xf1a18a,
                );
            }
        }
        if let Some(e) = &g.wild.encounter {
            let s = e.seconds.ceil() as u32;
            let top = mission_bottom + 5.;
            let left = w - 15. - MISSION_WIDTH;
            let guards = g.encounter_alive();
            let distance = e.pos.dist(p.pos);
            let ready = !e.kind.raid() && guards == 0;
            let title = e.kind.title().get(self.zh);
            let status = if ready && distance < 14. {
                Text("Safe", "已安全").get(self.zh).to_owned()
            } else {
                format!("{}:{:02}", s / 60, s % 60)
            };
            let title_lines =
                self.wrapped_lines(title, 16., MISSION_WIDTH - 26. - self.width(&status, 15.));
            let action = g.wild_context().unwrap_or(match e.kind {
                EncounterKind::Rescue if ready => Text("Approach the lioness", "靠近受困雌狮"),
                EncounterKind::Rescue => Text("Sneak in · L2  or  fight", "L2 潜入，或击退鬣狗"),
                EncounterKind::Carcass if ready => {
                    Text("Approach the carcass", "靠近猎物 · 最多三份")
                }
                EncounterKind::Carcass => Text("Drive off the scavengers", "击退猎物旁的鬣狗"),
                EncounterKind::Raid => Text("Repel the hyenas", "击退抢食的鬣狗"),
                EncounterKind::LionRaid => Text("Repel the rival pride", "击退来袭狮群"),
            });
            let action_lines = self.wrapped_lines(action.get(self.zh), 13., MISSION_WIDTH - 20.);
            let action_y = top + 9. + title_lines.len() as f32 * 17.;
            let bottom = action_y + 16. * action_lines.len() as f32 + 6.;
            panel(left, top, MISSION_WIDTH, bottom - top);
            for (i, line) in title_lines.iter().enumerate() {
                self.txt(
                    line,
                    left + 10.,
                    top + 6. + i as f32 * 17.,
                    16.,
                    EVENT_LILAC,
                );
            }
            self.right(&status, w - 25., top + 6., 15., SOFT);
            for (i, line) in action_lines.iter().enumerate() {
                self.txt(line, left + 10., action_y + i as f32 * 16., 13., INK);
            }
            if distance < 35.
                && objective.is_none_or(|(target, _)| target.dist(e.pos) > 5.)
                && (e.pos - a.camera.focus).dot(V2::from_angle(a.camera.yaw)) > -2.
            {
                let screen = unsafe {
                    r::GetWorldToScreenEx(
                        crate::geometry::v([e.pos.x, height(e.pos) + 2.4, e.pos.z]),
                        a.camera.raylib(),
                        w as i32,
                        480,
                    )
                };
                if (37.0..w - 37.).contains(&screen.x)
                    && (90.0..374.0).contains(&screen.y)
                    && (screen.y < 328. || screen.x > 238.)
                    && (screen.y > bottom + 12. || screen.x < left - 12.)
                    && (screen.y < 291. || screen.x < w - 150.)
                {
                    self.exclamation(screen.x, screen.y, 8., EVENT_LILAC);
                }
            }
        }
        let hint = g.combat_hint(&a.world);
        let cue = hint.map(|h| h.cue);
        let context = cue.map_or_else(|| g.context(), |hint| hint.prompt(p.stamina));
        let context = context.get(self.zh);
        let cw = self.width(context, 17.) + 28.;
        let left = (w - cw) / 2.;
        panel(left, 397., cw, 31.);
        let color = match cue {
            Some(CombatCue::Dodge | CombatCue::Sidestep) => 0xffbc8c,
            Some(CombatCue::Counter) => GOLD,
            Some(CombatCue::WaitClear) | None => INK,
        };
        if cue.is_some() {
            fill(left + 1., 398., cw - 2., 2., color, 255);
        }
        if let Some(threat) =
            hint.filter(|h| matches!(h.cue, CombatCue::Dodge | CombatCue::Sidestep))
        {
            let bearing = threat.bearing(p.pos, a.camera.yaw).get(self.zh);
            let bw = self.width(bearing, 15.) + 18.;
            panel((w - bw) * 0.5, 371., bw, 24.);
            self.center(bearing, w * 0.5, 374., 15., color);
        }
        self.center(context, w / 2., 403., 17., color);
        fill(0., 439., w, 41., 0x142b2a, 210);
        let mut x = 18.;
        for (key, text) in [
            ("A", Text("Attack", "攻击")),
            ("B", Text("Dodge", "闪避")),
            ("Y", Text("Roar", "吼叫")),
            ("R2", Text("Sprint", "冲刺")),
            ("SEL", Text("Journal", "日志")),
        ] {
            x += self.chip(key, text, x, 449.) + 13.;
        }
        self.right(
            Text("START  Menu", "START  菜单").get(self.zh),
            w - 18.,
            452.,
            13.,
            SOFT,
        );
        let briefing = g
            .instinct_performance_text()
            .or_else(|| g.instinct_camp_words())
            .or_else(|| a.current_briefing());
        let field_line = g
            .narrative
            .subtitle
            .as_ref()
            .filter(|_| a.field_subtitle_visible());
        let spoken = (!a.photo)
            .then(|| g.mainline_scene_caption())
            .flatten()
            .or_else(|| briefing.map(|words| (None, words)))
            .or_else(|| {
                field_line.map(|subtitle| {
                    let speaker = g.dialogue_speaker(subtitle.dialogue, subtitle.line);
                    (
                        (speaker.1 != "旁白").then_some(speaker),
                        g.dialogue_words(subtitle.dialogue, subtitle.line),
                    )
                })
            });
        if let Some((speaker, words)) = spoken {
            let sw = (w - 278.).min(520.);
            let x = 20.;
            let rows = self.wrapped_lines(words.get(self.zh), 17., sw - 24.);
            let named = speaker.is_some();
            let text_y = if named { 27. } else { 5. };
            let h = text_y + 4. + rows.len() as f32 * 23.8;
            let y = 343. - h;
            if let Some(speaker) = speaker {
                self.txt(speaker.get(self.zh), x + 13., y + 6., 15., 0x18211b);
                self.text(speaker, x + 12., y + 5., 15., GOLD);
            }
            self.wrap(
                words.get(self.zh),
                x + 13.,
                y + text_y + 1.,
                17.,
                sw - 24.,
                0x18211b,
            );
            self.wrap(words.get(self.zh), x + 12., y + text_y, 17., sw - 24., INK);
        }
        for (i, notice) in g
            .notices
            .iter()
            .rev()
            .take(1)
            .filter(|_| spoken.is_none())
            .enumerate()
        {
            let tw = (self.width(notice.text.get(self.zh), 15.) + 28.).min(w - 40.);
            let x = (w - tw) / 2.;
            let y = 216. + i as f32 * 49.;
            panel(x, y, tw, 43.);
            self.wrap(
                notice.text.get(self.zh),
                x + 12.,
                y + 5.,
                15.,
                tw - 24.,
                GOLD,
            );
        }
        if p.stalking {
            self.text(Text("STALKING", "潜行中"), 18., 119., 13., GREEN);
        }
        if p.hunger < 25. {
            self.text(
                if g.pride.stores > 0 {
                    Text("Hungry · eat to recover", "饥饿 · 进食恢复体力")
                } else {
                    Text("Hungry · hunt for food", "饥饿 · 尽快狩猎补充食物")
                },
                18.,
                139.,
                15.,
                GOLD,
            );
        }
        if g.target.is_some() {
            self.text(
                if p.stamina < 9. {
                    Text("Rest to recover stamina", "体力不足，后撤恢复")
                } else {
                    Text("A Bite  ·  B Dodge", "A 扑咬 · B 闪避")
                },
                18.,
                163.,
                15.,
                INK,
            );
            bar(18., 184., 105., 5., 1. - p.attack / 0.52, GOLD);
        }
    }
    fn mission(&self, game: &Game, hint: Option<Text>) -> f32 {
        let right = self.width - 15.;
        let top = 65.;
        let Some(chapter) = CHAPTERS.get(game.chapter) else {
            let caption = Text("The wild is yours", "旷野属于你").get(self.zh);
            let width = self.width(caption, 20.) + 20.;
            panel(right - width, top, width, 35.);
            self.txt(caption, right - width + 10., top + 7., 20., INK);
            return top + 35.;
        };
        let width = MISSION_WIDTH;
        let left = right - width;
        let number = if game.food_mission().is_some() {
            Text("MAIN", "主线").get(self.zh).to_owned()
        } else {
            format!("{}/{}", game.chapter + 1, CHAPTERS.len())
        };
        let (done, total) = game.progress();
        let progress = if game.food_mission().is_some() {
            format!("{done}/{total} {}", Text("food", "份").get(self.zh))
        } else {
            format!("{done}/{total}")
        };
        let action_width = width - 24. - self.width(&progress, 14.);
        let title = self.wrapped_lines(
            game.chapter_brief().0.get(self.zh),
            18.,
            width - 24. - self.width(&number, 13.),
        );
        let action =
            self.wrapped_lines(hint.unwrap_or(chapter.hint).get(self.zh), 14., action_width);
        let action_y = top + 8. + title.len() as f32 * 21.;
        let bottom = action_y + action.len() as f32 * 18. + 9.;
        panel(left, top, width, bottom - top);
        for (i, line) in title.iter().enumerate() {
            self.txt(line, left + 8., top + 7. + i as f32 * 21., 18., INK);
        }
        self.right(&number, right - 8., top + 8., 13., SOFT);
        for (i, line) in action.iter().enumerate() {
            self.txt(line, left + 8., action_y + i as f32 * 18., 14., GOLD);
        }
        self.right(
            &progress,
            right - 8.,
            action_y + (action.len() - 1) as f32 * 18.,
            14.,
            SOFT,
        );
        fill(left + 8., bottom - 5., width - 16., 2., EDGE, 200);
        fill(
            left + 8.,
            bottom - 5.,
            (width - 16.) * (done as f32 / total as f32).clamp(0., 1.),
            2.,
            GOLD,
            255,
        );
        bottom
    }
    fn story(&mut self, a: &App) {
        let w = self.width;
        let scene = &STORY_SCENES[a.story_scene];
        let idx = if scene.chapter == 12 {
            if a.game.intruder_kill_species() == Species::Elephant {
                21
            } else {
                6
            }
        } else if a.game.cub_killed() && scene.chapter == 7 {
            15
        } else if a.game.cub_killed() && scene.chapter == 23 {
            17
        } else {
            scene.illustration as usize
        };
        let bytes: &[u8] = match idx {
            0 => include_bytes!("../assets/screenplay/0.png"),
            1 => include_bytes!("../assets/screenplay/1.png"),
            2 => include_bytes!("../assets/screenplay/2.png"),
            3 => include_bytes!("../assets/screenplay/3.png"),
            4 => include_bytes!("../assets/screenplay/4.png"),
            5 => include_bytes!("../assets/screenplay/5.png"),
            6 => include_bytes!("../assets/screenplay/6.png"),
            7 => include_bytes!("../assets/screenplay/7.png"),
            10 => include_bytes!("../assets/screenplay/10.png"),
            11 => include_bytes!("../assets/screenplay/11.png"),
            12 => include_bytes!("../assets/screenplay/12.png"),
            15 => include_bytes!("../assets/screenplay/bereaved-reunion.png"),
            17 => include_bytes!("../assets/screenplay/bereaved-home.png"),
            18 => include_bytes!("../assets/screenplay/splitrock-standoff.png"),
            19 => include_bytes!("../assets/screenplay/west-boundary.png"),
            20 => include_bytes!("../assets/screenplay/thorn-boundary.png"),
            21 => include_bytes!("../assets/screenplay/west-slope-elephant.png"),
            _ => include_bytes!("../assets/screenplay/14.png"),
        };
        if self.story.is_none_or(|c| c.0 != idx) {
            unsafe {
                if let Some((_, texture)) = self.story.take() {
                    r::UnloadTexture(texture);
                }
                let img =
                    r::LoadImageFromMemory(c".png".as_ptr(), bytes.as_ptr(), bytes.len() as i32);
                let tex = r::LoadTextureFromImage(img);
                r::UnloadImage(img);
                r::SetTextureFilter(tex, r::TextureFilter::TEXTURE_FILTER_BILINEAR as i32);
                self.story = Some((idx, tex));
            }
        }
        fill(0., 0., w, 480., 0x263730, 255);
        let imgw = (w - 44.).min(504.);
        let choosing = a.story_choice_active();
        let picture_w = imgw.min(if choosing { 320. } else { 464. });
        let imgh = picture_w * 9. / 16.;
        let x = (w - imgw) / 2.;
        let y = 45.;
        let tex = self.story.unwrap().1;
        unsafe {
            r::DrawTexturePro(
                tex,
                rect(0., 0., tex.width as f32, tex.height as f32),
                rect((w - picture_w) / 2., y, picture_w, imgh),
                point(0., 0.),
                0.,
                rgb(0xffffff),
            );
        }
        fill((w - picture_w) / 2., y - 2., picture_w, 2., GOLD, 255);
        self.text(scene.title, x, 12., 25., GOLD);
        self.right(
            &format!("{}/{}", a.story_line + 1, scene.lines.len()),
            x + imgw,
            18.,
            16.,
            SOFT,
        );
        let text_y = if choosing { 234. } else { 310. };
        panel(x, text_y, imgw, 98.);
        self.wrap(
            a.story_words().get(self.zh),
            x + 12.,
            text_y + 7.,
            17.,
            imgw - 24.,
            INK,
        );
        if choosing {
            for (i, (label, effect)) in Game::story_choices(scene.chapter)
                .unwrap()
                .into_iter()
                .enumerate()
            {
                let top = 337. + i as f32 * 53.;
                panel(x, top, imgw, 48.);
                if a.choice == i {
                    fill(x, top, 3., 48., GOLD, 255);
                }
                self.text(
                    label,
                    x + 12.,
                    top + 3.,
                    17.,
                    if a.choice == i { GOLD } else { INK },
                );
                self.wrap(
                    effect.get(self.zh),
                    x + 12.,
                    top + 24.,
                    14.,
                    imgw - 24.,
                    SOFT,
                );
            }
            if scene.chapter == 6 {
                let end = self.chip("X", Text("Restrain claws", "收敛利爪"), x, 451.);
                self.chip("Y", Text("Kill the cub", "杀死幼崽"), x + end + 14., 451.);
            } else {
                self.chip("A", Text("Confirm choice", "确认选择"), x, 451.);
                self.right(
                    Text("Stick / arrows · Choose", "摇杆 / 方向键 · 选择").get(self.zh),
                    x + imgw,
                    455.,
                    14.,
                    SOFT,
                );
            }
            return;
        }
        if a.story_line + 1 == scene.lines.len() {
            let next = if a.story_replaying() {
                a.game
                    .story_choice_result(scene.chapter)
                    .unwrap_or(a.story_next())
            } else {
                a.story_next()
            };
            let next_rows = self.wrapped_lines(next.get(self.zh), 15., imgw - 25.);
            let next_y = 447. - next_rows.len() as f32 * 18.;
            self.quest_mark(x + 9., next_y + 8., 8.);
            for (i, line) in next_rows.iter().enumerate() {
                self.txt(line, x + 25., next_y + i as f32 * 18., 15., GOLD);
            }
        }
        self.chip(
            "A",
            if a.story_line + 1 == scene.lines.len() {
                Text("Continue", "继续")
            } else {
                Text("Next", "下一句")
            },
            x,
            451.,
        );
        self.chip(
            "B",
            if a.story_replaying() {
                Text("Back", "返回")
            } else {
                Text("Skip", "跳过")
            },
            x + imgw - 75.,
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
                a.species.health()
            };
            if a.health < max_health
                || a.roar_exposure > 0.
                || g.target == Some(a.id)
                || a.windup > 0.
                || a.species.large()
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
                if a.roar_exposure > 0. {
                    self.center(
                        &format!(
                            "{} {:.0}s",
                            Text("Damage ×2", "受伤害×2").get(self.zh),
                            a.roar_exposure.ceil()
                        ),
                        p.x,
                        p.y + 8.,
                        15.,
                        GOLD,
                    );
                }
            }
        }
    }
    fn pause(&self, a: &App) {
        fill(0., 0., self.width, 480., 0x102a2c, 165);
        let x = (self.width - 350.) / 2.;
        panel(x, 61., 350., 351.);
        self.center(
            Text("A MOMENT OF STILLNESS", "片刻宁静").get(self.zh),
            self.width / 2.,
            82.,
            27.,
            GOLD,
        );
        for (i, o) in crate::app::PAUSE_OPTIONS.iter().enumerate() {
            self.option(
                *o,
                None,
                x + 20.,
                131. + i as f32 * 41.,
                310.,
                a.choice == i,
            );
        }
        self.chip("START", Text("Resume", "继续"), x + 20., 423.);
        self.chip("B", Text("Return", "返回"), x + 251., 423.);
    }
    fn shell(&self, title: Text, sub: Text) {
        fill(0., 0., self.width, 480., 0x223630, 255);
        fill(0., 0., self.width, 4., 0xb98a52, 255);
        fill(28., 64., 42., 2., GOLD, 255);
        self.text(title, 28., 23., 30., INK);
        self.right(sub.get(self.zh), self.width - 28., 34., 14., SOFT);
        line(28., 66., self.width - 28., 66., EDGE);
    }
    fn journal(&self, a: &App) {
        let w = self.width;
        let g = &a.game;
        self.shell(
            Text("FIELD JOURNAL", "旷野日志"),
            Text("THE STORY OF YOUR PRIDE", "你的狮群故事"),
        );
        let tabs = [
            Text("Atlas", "地图"),
            Text("Journey", "旅程"),
            Text("Growth", "成长"),
            Text("Pride", "狮群"),
            Text("Deeds", "成就"),
        ];
        let tw = (w - 56.) / 5.;
        for (i, t) in tabs.iter().enumerate() {
            let x = 28. + i as f32 * tw;
            if a.tab == i {
                fill(x, 77., tw - 6., 30., 0x435747, 255);
                fill(x, 105., tw - 6., 2., GOLD, 255);
            }
            self.center(
                t.get(self.zh),
                x + tw / 2. - 3.,
                82.,
                17.,
                if a.tab == i { GOLD } else { SOFT },
            );
        }
        match a.tab {
            0 => self.atlas(g),
            1 => self.journey(a),
            2 => self.growth(a),
            3 if a.food_book_open => self.food_book(g),
            3 => self.pride(a),
            _ => self.deeds(a),
        }
        line(28., 440., w - 28., 440., EDGE);
        if a.tab == 3 && a.food_book_open {
            self.chip("X / B", Text("Back to roster", "返回排班"), 28., 451.);
            return;
        }
        if a.tab == 3 && a.duty_menu.is_some() {
            self.chip("Up / Down", Text("Choose duty", "选择任务"), 28., 451.);
            self.chip("A", Text("Assign", "派遣"), 190., 451.);
            self.chip("B", Text("Cancel", "取消"), w - 113., 451.);
            return;
        }
        self.chip("L1 / R1", Text("Pages", "翻页"), 28., 451.);
        if a.tab == 1 {
            self.chip("A", Text("Replay", "回看"), 177., 451.);
            self.chip("X", Text("Field memories", "旷野见闻"), 282., 451.);
        } else if a.tab == 3 {
            if !g.final_hunt_active() {
                self.chip("A", Text("Set duty", "安排任务"), 190., 451.);
            }
            self.chip("X", Text("Food ledger", "食物账本"), 338., 451.);
        } else {
            self.chip("A", Text("Choose", "确认"), 190., 451.);
        }
        self.chip("B", Text("Return", "返回"), w - 113., 451.);
    }
    fn radar(&self, g: &Game, objective: Option<V2>) {
        let center = V2::new(self.width - 76., 365.);
        let radius = 60.;
        let project = |p: V2| center + (p - g.player.pos) * 0.6;
        let clamp_pin = |p: V2| {
            let delta = project(p) - center;
            center + delta.unit() * delta.len().min(radius - 12.)
        };
        unsafe {
            r::DrawCircleV(point(center.x, center.z), radius, rgba(TEAL, 237));
            for (size, color) in [(20., EDGE), (40., EDGE), (60., GOLD)] {
                r::DrawCircleLines(center.x as i32, center.z as i32, size, rgba(color, 160));
            }
        }
        let segment = |a: V2, b: V2, color| {
            let a = project(a) - center;
            let b = project(b) - center;
            let d = b - a;
            let aa = d.dot(d);
            if aa < 0.0001 {
                return;
            }
            let bb = 2. * a.dot(d);
            let cc = a.dot(a) - (radius - 2.) * (radius - 2.);
            let disc = bb * bb - 4. * aa * cc;
            if disc < 0. {
                return;
            }
            let low = ((-bb - disc.sqrt()) / (2. * aa)).max(0.);
            let high = ((-bb + disc.sqrt()) / (2. * aa)).min(1.);
            if low <= high {
                let start = center + a + d * low;
                let end = center + a + d * high;
                line(start.x, start.z, end.x, end.z, color);
            }
        };
        for (i, &p) in world::perimeter().iter().enumerate() {
            segment(
                p,
                world::perimeter()[(i + 1) % world::perimeter().len()],
                0xac9473,
            );
        }
        let access = g.access();
        for (a, b) in access.ridge_segments() {
            segment(a, b, 0xac9473);
        }
        let mark = |p: V2, size, color, round| {
            let at = project(p);
            if at.dist(center) <= radius - size - 3. && access.contains(p) {
                if round {
                    dot(at.x, at.z, size, color);
                } else {
                    diamond(at.x, at.z, size, color);
                }
            }
        };
        mark(CAMP, 4., 0xeee1b3, false);
        mark(
            WEST_BOUNDARY,
            3.,
            if g.chapter > 9 || g.chapter == 9 && g.campaign.steps & 1 != 0 {
                GREEN
            } else {
                GOLD
            },
            false,
        );
        for (i, &stone) in STONES.iter().enumerate() {
            mark(
                stone,
                3.,
                if g.territories[i] { GREEN } else { 0xbc9361 },
                false,
            );
        }
        for (i, p) in [WATER, SPRING].into_iter().enumerate() {
            if i == 1 && !g.discoveries[4] {
                continue;
            }
            mark(
                p,
                4.,
                if g.waters() > i as u32 {
                    0x9dd7bf
                } else {
                    0x69a6a2
                },
                true,
            );
        }
        for (i, den) in RIVAL_DENS.iter().enumerate() {
            if let Some(state) = g.den_state(i) {
                let color = match state {
                    DenState::Guarded(_) => 0xed9175,
                    DenState::Clear => EVENT_LILAC,
                    DenState::Secured | DenState::Ally => GREEN,
                };
                let at = project(den.pos);
                if state == DenState::Clear && at.dist(center) < radius - 10. {
                    self.exclamation(at.x, at.z, 5., color);
                } else {
                    mark(den.pos, 4., color, false);
                }
            }
        }
        if let Some((_, zebra, bend)) = g.herd_route() {
            segment(zebra, bend, GOLD);
            mark(bend, 3., GOLD, false);
        }
        let main = objective.map(clamp_pin);
        if let Some(event) = &g.wild.encounter {
            let mut at = clamp_pin(event.pos);
            if let Some(main) = main.filter(|p| p.dist(at) < 21.) {
                let delta = main - center;
                let angle = delta.z.atan2(delta.x) + 0.48;
                at = center
                    + V2::new(angle.cos(), angle.sin()) * delta.len().max(24.).min(radius - 12.);
            }
            self.exclamation(at.x, at.z, 7., EVENT_LILAC);
        }
        if let Some(at) = main {
            self.quest_mark(at.x, at.z, 7.);
        }
        let heading = V2::from_angle(g.player.yaw);
        let tip = center + heading * 10.;
        line(center.x, center.z, tip.x, tip.z, INK);
        dot(center.x, center.z, 3., INK);
        self.center("N", center.x, center.z - radius + 3., 12., SOFT);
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
        if let Some(encounter) = &g.wild.encounter {
            let site = project(encounter.pos);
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
    fn map_features(&self, g: &Game, x: f32, y: f32, s: f32, full: bool) {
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
                self.map_patch(V2::new(x, y), s, patch, TEAL, 210);
            }
        }
        for (p, q) in a.ridge_segments() {
            self.map_segment(V2::new(x, y), s, p, q, 0xac9473);
        }
        for (i, p) in world::perimeter().iter().enumerate() {
            let next = world::perimeter()[(i + 1) % world::perimeter().len()];
            line(
                x + p.x * s,
                y + p.z * s,
                x + next.x * s,
                y + next.z * s,
                0xac9473,
            );
        }
        for (i, p) in [WATER, SPRING].into_iter().enumerate() {
            if a.contains(p) && (i == 0 || g.discoveries[4]) {
                dot(
                    x + p.x * s,
                    y + p.z * s,
                    if full { 8. } else { 4. },
                    if g.waters() > i as u32 {
                        0x9dd7bf
                    } else {
                        0x69a6a2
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
                DenState::Guarded(_) => (d.name, 0xed9175),
                DenState::Clear => (Text("Y · Secure outpost", "Y · 宣示据点"), EVENT_LILAC),
                DenState::Secured => (Text("Trail secured", "通道已守住"), GREEN),
                DenState::Ally => (Text("Thorn allies", "荆棘盟友"), GREEN),
            };
            if state == DenState::Clear {
                self.exclamation(dx, dy, if full { 7. } else { 5. }, color);
            } else {
                diamond(dx, dy, if full { 7. } else { 4. }, color);
            }
            if full {
                let title = label.get(self.zh);
                if let DenState::Guarded(guards) = state {
                    self.center(&format!("{title} · {guards}"), dx, dy + 9., 12., color);
                } else {
                    self.center(title, dx, dy + 9., 12., color);
                }
            }
        }
    }
    fn atlas(&self, g: &Game) {
        let w = self.width;
        let mw = w - 270.;
        let x = 34.;
        let y = 121.;
        let h = 299.;
        fill(x, y, mw, h, 0x34463a, 255);
        for i in 0..12 {
            line(x, y + i as f32 * 27., x + mw, y + i as f32 * 27., 0x40523f);
        }
        for i in 0..14 {
            line(x + i as f32 * 27., y, x + i as f32 * 27., y + h, 0x40523f);
        }
        let scale = ((mw - 28.) / (2. * world::PLAY_X))
            .min((h - 32.) / (world::PLAY_Z_POS - world::PLAY_Z_NEG));
        let cx = x + mw / 2.;
        let cy = y + 157.;
        self.map_features(g, cx, cy, scale, true);
        for (p, name) in [
            (CAMP, Text("DEN", "营地")),
            (LOOKOUT, Text("ACACIA", "古树")),
            (BOSS, Text("RIDGE", "赤岩")),
            (CUB, Text("RAVINE", "沟谷")),
            (WEST_BOUNDARY, Text("WEST BORDER", "西坡")),
            (THORN_HUNT_GROUND, Text("THORN HUNT", "荆棘猎场")),
        ] {
            if !g.access().contains(p) {
                continue;
            }
            self.map_dot(p, cx, cy, scale, INK, 4.);
            self.center(
                name.get(self.zh),
                cx + p.x * scale,
                cy + p.z * scale + 7.,
                12.,
                SOFT,
            );
        }
        for (i, s) in STONES.iter().enumerate() {
            if !g.access().contains(*s) {
                continue;
            }
            self.map_dot(
                *s,
                cx,
                cy,
                scale,
                if g.territories[i] { GREEN } else { GOLD },
                6.,
            );
        }
        self.map_dot(
            WEST_BOUNDARY,
            cx,
            cy,
            scale,
            if g.chapter > 9 || g.chapter == 9 && g.campaign.steps & 1 != 0 {
                GREEN
            } else {
                GOLD
            },
            6.,
        );
        for (i, (p, _)) in DISCOVERIES.iter().enumerate() {
            if g.discoveries[i] && g.access().contains(*p) {
                dot(cx + p.x * scale, cy + p.z * scale, 2., GREEN);
            }
        }
        for hunter in 0..HUNTERS.len() {
            if g.hunter_available(hunter) && g.duty(hunter) == Duty::Forage {
                let site = if hunter == 0 {
                    g.pride.pos
                } else {
                    g.pride.companions[hunter - 1].pos
                };
                self.map_dot(site, cx, cy, scale, GREEN, 4.);
                self.txt(
                    HUNTERS[hunter].get(self.zh),
                    cx + site.x * scale + 5.,
                    cy + site.z * scale + if hunter % 2 == 0 { -15. } else { 4. },
                    12.,
                    INK,
                );
            }
        }
        let p = g.player.pos;
        dot(cx + p.x * scale, cy + p.z * scale, 6., 0x193933);
        self.map_dot(p, cx, cy, scale, INK, 5.);
        let objective = g.objective().map(|(pos, _)| pos);
        self.map_objectives(g, objective, V2::new(cx, cy), scale, 10.);
        self.txt("N", cx, y + 8., 15., INK);
        let tx = w - 218.;
        self.text(Text("NEXT FOOTSTEPS", "下一段足迹"), tx, 126., 15., GOLD);
        let title = g.chapter_brief().0;
        let title_bottom = self.wrap(title.get(self.zh), tx, 151., 23., 180., INK);
        let hint = if g.chapter >= CHAPTERS.len()
            && (0..RIVAL_DENS.len())
                .any(|i| matches!(g.den_state(i), Some(DenState::Guarded(_) | DenState::Clear)))
        {
            Text(
                "Clear the guards. Mark the outpost with Y.",
                "击退守卫，在据点按 Y 守住通道。",
            )
        } else {
            g.objective_hint()
        };
        let hint_bottom = self.wrap(hint.get(self.zh), tx, title_bottom + 8., 16., 180., SOFT);
        if g.food_mission().is_some() {
            let (done, total) = g.progress();
            self.txt(
                &format!("{done}/{total} {}", Text("food", "份食物").get(self.zh)),
                tx,
                hint_bottom + 8.,
                16.,
                GOLD,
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
                GREEN,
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
            INK,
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
            INK,
        );
        if let Some(event) = &g.wild.encounter {
            self.exclamation(tx + 7., 409., 7., EVENT_LILAC);
            self.text(event.kind.title(), tx + 22., 401., 14., EVENT_LILAC);
        }
    }
    fn journey(&self, a: &App) {
        if a.memories_open {
            self.memories(a);
            return;
        }
        let g = &a.game;
        let w = self.width;
        let chapter = CHAPTERS.get(g.chapter);
        self.text(
            g.food_mission()
                .map(|m| m.title)
                .or_else(|| chapter.map(|c| c.title))
                .unwrap_or(Text("Heart of the wild", "旷野之心")),
            34.,
            121.,
            26.,
            GOLD,
        );
        let (goal, context) = g.chapter_brief();
        let goal_bottom = if g.food_mission().is_some() {
            let (done, total) = g.progress();
            self.wrap(
                &format!(
                    "{}  {done}/{total} {}",
                    Text("Food reserves", "食物储备").get(self.zh),
                    Text("portions", "份").get(self.zh),
                ),
                34.,
                155.,
                18.,
                w - 68.,
                GOLD,
            )
        } else {
            self.wrap(goal.get(self.zh), 34., 155., 18., w - 68., GOLD)
        };
        let context_bottom = self.wrap(
            context.get(self.zh),
            34.,
            goal_bottom + 6.,
            17.,
            w - 68.,
            INK,
        );
        let hint_bottom = self.wrap(
            g.objective_hint().get(self.zh),
            34.,
            context_bottom + 6.,
            14.,
            w - 68.,
            SOFT,
        );
        let heading_y = hint_bottom + 10.;
        self.text(
            Text("ILLUSTRATED STORY", "插画故事"),
            34.,
            heading_y,
            15.,
            GOLD,
        );
        let reached = STORY_SCENES.iter().filter(|s| g.story_unlocked(s)).count();
        self.right(
            &format!("{reached} / {}", STORY_SCENES.len()),
            w - 34.,
            heading_y,
            15.,
            SOFT,
        );
        let list_y = heading_y + 26.;
        let visible = ((429. - list_y) / 43.).floor().max(1.) as usize;
        let start = a.choice.saturating_sub(visible - 1);
        for (i, index) in a
            .story_journal_indices()
            .into_iter()
            .enumerate()
            .skip(start)
            .take(visible)
        {
            let scene = &STORY_SCENES[index];
            let y = list_y + (i - start) as f32 * 43.;
            let unlocked = g.story_unlocked(scene);
            self.option(
                if unlocked {
                    scene.title
                } else {
                    Text("Scene not reached", "尚未到达的章节")
                },
                if unlocked {
                    Some(Text("Replay", "回看").get(self.zh))
                } else {
                    None
                },
                34.,
                y,
                w - 68.,
                unlocked && a.choice == i,
            );
        }
    }
    fn memories(&self, a: &App) {
        let memories = a.game.field_memories();
        self.text(Text("FIELD MEMORIES", "旷野见闻"), 34., 121., 26., GOLD);
        let start = a.choice.saturating_sub(2);
        for (i, (title, _)) in memories.iter().enumerate().skip(start).take(3) {
            self.option(
                *title,
                None,
                34.,
                166. + (i - start) as f32 * 38.,
                self.width - 68.,
                i == a.choice,
            );
        }
        if let Some((_, text)) = memories.get(a.choice) {
            self.wrap(text.get(self.zh), 46., 291., 17., self.width - 92., INK);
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
                SOFT,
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
        let speaker = a.game.dialogue_speaker(a.dialogue_id, a.dialogue_line);
        let named = speaker.1 != "旁白";
        if named {
            self.text(speaker, 40., 309., 21., GOLD);
        }
        self.wrap(
            a.game
                .dialogue_words(a.dialogue_id, a.dialogue_line)
                .get(self.zh),
            40.,
            if named { 345. } else { 309. },
            19.,
            self.width - 80.,
            INK,
        );
        self.chip("A / X", Text("Continue", "继续"), 40., 424.);
        self.chip("B", Text("Close", "结束交谈"), self.width - 161., 424.);
    }
    fn growth(&self, a: &App) {
        let g = &a.game;
        let w = self.width;
        self.text(
            Text("BECOME WHO YOU ARE", "成为旷野的主人"),
            34.,
            124.,
            23.,
            GOLD,
        );
        self.right(
            &format!(
                "{} {}",
                g.player.points,
                Text("points to spend", "可用点数").get(self.zh)
            ),
            w - 35.,
            131.,
            17.,
            INK,
        );
        bar(
            34.,
            167.,
            w - 68.,
            5.,
            g.player.xp as f32 / g.player.next_xp() as f32,
            GOLD,
        );
        self.txt(
            &format!(
                "LEVEL {}   ·   {} / {} XP",
                g.player.level,
                g.player.xp,
                g.player.next_xp()
            ),
            34.,
            180.,
            14.,
            SOFT,
        );
        for (i, (name, desc)) in SKILLS.iter().enumerate() {
            let y = 222. + i as f32 * 66.;
            self.option(*name, None, 34., y, w - 68., a.choice == i);
            self.text(*desc, 59., y + 37., 14., SOFT);
            for j in 0..5 {
                diamond(
                    w - 157. + j as f32 * 23.,
                    y + 18.,
                    5.,
                    if j < g.player.skills[i] { GOLD } else { EDGE },
                );
            }
        }
    }
    fn pride(&self, a: &App) {
        let g = &a.game;
        let w = self.width;
        if g.final_hunt_active() {
            self.text(
                Text("THE PRIDE'S LAST HUNT", "狮群最后的寻猎"),
                34.,
                120.,
                25.,
                GOLD,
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
                SOFT,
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
                GOLD,
            );
            self.text(
                Text(
                    "Stored assignments resume after the final roar.",
                    "岩顶狮吼、主线结束后恢复排班。",
                ),
                34.,
                305.,
                18.,
                SOFT,
            );
            return;
        }
        let editing = a.duty_menu.and_then(|i| g.duty_choices(a.choice).nth(i));
        let proposed = editing.map(|d| (a.choice, d));
        let paused = g.work_paused() && (0..HUNTERS.len()).any(|i| g.hunter_available(i));
        let caught = g.food_today().gathered;
        let x = 34.;
        let left = ((w - 82.) * 0.42).clamp(166., 286.);
        let right = x + left + 16.;
        let lane = w - x - right;
        let raid = g.raid_chance(proposed);
        let guard = g.duty_holder(Duty::Guard, proposed);
        if paused {
            fill(x, 112., w - 2. * x, 44., 0x553327, 255);
            fill(x, 112., 4., 44., 0xffbc8c, 255);
            self.text(
                Text("NO FOOD · DEN WORK PAUSED", "食物耗尽 · 独猎守卫暂停"),
                x + 12.,
                114.,
                25.,
                0xffd099,
            );
            self.text(
                Text(
                    "Hunters still follow. Collect food to resume den work.",
                    "打猎同伴继续随行，拾取食物后恢复独猎守卫",
                ),
                x + 12.,
                141.,
                14.,
                INK,
            );
        } else {
            self.text(Text("DEN MANAGEMENT", "营地调度"), x, 120., 25., GOLD);
            self.right(
                &format!(
                    "{} {}   ·   {} {}",
                    g.members(),
                    Text("lions", "只狮子").get(self.zh),
                    g.waters(),
                    Text("water sources", "处水源").get(self.zh),
                ),
                w - x,
                128.,
                15.,
                SOFT,
            );
            self.text(
                Text(
                    "Food is consumed as the pride feeds",
                    "狮群进食时扣除食物，收获依实际击杀",
                ),
                x,
                144.,
                12.,
                SOFT,
            );
        }
        panel(x, 158., left, 109.);
        for (i, (label, number)) in [
            (
                Text("Food", "食物"),
                format!("{} / {}", g.pride.stores, g.food_capacity()),
            ),
            (Text("Solo hunting catch", "独猎收获"), format!("+{caught}")),
            (
                Text("Pride members", "狮群成员"),
                format!("{}", g.members()),
            ),
            (
                Text("Next catch", "后续收获"),
                Text("Depends on kills", "依实际击杀")
                    .get(self.zh)
                    .to_owned(),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 165. + i as f32 * 24.;
            self.text(label, x + 11., y + 1., 14., SOFT);
            self.right(
                &number,
                x + left - 11.,
                y,
                19.,
                if paused && i <= 1 {
                    0xf0ac85
                } else if i == 3 {
                    GREEN
                } else {
                    INK
                },
            );
        }
        panel(x, 275., left, 105.);
        self.text(Text("DEN GUARD", "营地守卫"), x + 11., 283., 16., GOLD);
        self.right(
            if guard.is_some() && !paused {
                "1/1"
            } else {
                "0/1"
            },
            x + left - 11.,
            283.,
            15.,
            SOFT,
        );
        let guard_name = if paused && guard.is_some() {
            Text("Out of food · off duty", "缺食 · 暂停值守")
        } else {
            guard.map_or(Text("Vacant", "无人值守"), |i| HUNTERS[i])
        };
        self.text(guard_name, x + 11., 306., 16., INK);
        let current_raid = g.raid_chance(None);
        let risk = if editing.is_some() && current_raid != raid {
            format!("{current_raid}% > {raid}%")
        } else {
            format!("{raid}%")
        };
        self.text(
            Text("Camp raid risk", "营地遇袭概率"),
            x + 11.,
            333.,
            14.,
            SOFT,
        );
        self.right(
            &risk,
            x + left - 11.,
            329.,
            19.,
            if raid == 30 { 0xf0ac85 } else { GREEN },
        );
        let warning = if g.wild.encounter.as_ref().is_some_and(|e| e.kind.raid()) {
            if g.raid_defender().is_some() {
                Text("Guard fighting · check the map", "守卫迎战中 · 查看地图")
            } else {
                Text("Raid active · check the map", "突袭进行中 · 查看地图")
            }
        } else if g.wild.raid_checked && editing.is_some() {
            Text(
                "Next raid check uses these duties",
                "下次袭击判定按当前排班守卫",
            )
        } else if raid == 0 {
            Text("No nearby rivals", "附近没有敌对狮群")
        } else {
            Text("If missed: up to 2 meals lost", "超时最多损失 2 份")
        };
        self.text(warning, x + 11., 355., 13., SOFT);

        if g.pride.cub {
            self.text(Text("Nara's cub", "纳拉的幼狮"), x + 11., 392., 15., SOFT);
            self.right(
                &format!("{}/18", g.pride.cub_fed.min(18)),
                x + left - 11.,
                392.,
                15.,
                SOFT,
            );
            bar(
                x + 11.,
                417.,
                left - 22.,
                5.,
                (g.pride.cub_fed as f32 / 18.).min(1.),
                GREEN,
            );
        }

        if editing.is_some() {
            self.txt(
                &format!(
                    "{} · {}",
                    HUNTERS[a.choice].get(self.zh),
                    Text("Assign duty", "安排任务").get(self.zh)
                ),
                right,
                158.,
                20.,
                GOLD,
            );
            for (i, role) in g.duty_choices(a.choice).enumerate() {
                let effect = self.duty_effect(g, a.choice, role, true);
                self.duty_card(
                    role.name(),
                    &effect,
                    right,
                    186. + i as f32 * 48.,
                    lane,
                    a.duty_menu == Some(i),
                    true,
                    false,
                );
            }
        } else {
            self.text(Text("HUNTER ROSTER", "成年狮排班"), right, 158., 20., GOLD);
            for (i, name) in HUNTERS.into_iter().enumerate() {
                let role = g.duty(i);
                let available = g.hunter_available(i);
                let name = if i >= 2 && !available {
                    Text("Unknown hunter", "尚未结识的猎手")
                } else {
                    name
                };
                let value = if g.hunter_recovering(i) {
                    format!(
                        "{} · {}",
                        role.name().get(self.zh),
                        Text("Resting until healed", "养伤中 · 恢复后归队").get(self.zh)
                    )
                } else if paused && available && matches!(role, Duty::Forage | Duty::Guard) {
                    format!(
                        "{} · {}",
                        role.name().get(self.zh),
                        Text("Paused", "缺食暂停").get(self.zh)
                    )
                } else if available {
                    let effect = self.duty_effect(g, i, role, false);
                    format!("{} · {effect}", role.name().get(self.zh))
                } else {
                    match i {
                        0 => Text("Befriend Sena at the old acacia", "在古金合欢树下结伴"),
                        1 => Text(
                            "Help Nara feel safe by the painted stones",
                            "在彩绘岩旁安抚后加入",
                        ),
                        _ => Text("Meet on your journey", "在旅途中结识"),
                    }
                    .get(self.zh)
                    .to_owned()
                };
                self.duty_card(
                    name,
                    &value,
                    right,
                    186. + i as f32 * 48.,
                    lane,
                    a.choice == i,
                    available,
                    paused && available && role != Duty::Idle,
                );
            }
            self.text(
                if paused {
                    Text(
                        "Collect food to resume duties",
                        "先狩猎补充食物，原排班随即恢复",
                    )
                } else {
                    Text(
                        "One duty per member · Changes are saved",
                        "每位成年狮只承担一项任务 · 派遣后自动保存",
                    )
                },
                right,
                395.,
                13.,
                if paused { 0xf0ac85 } else { SOFT },
            );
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
        self.food_balance(g.food_balance(), 34., width, true);
    }
    fn food_balance(&self, day: FoodBalance, x: f32, width: f32, current: bool) {
        panel(x, 159., width, 262.);
        let indent = x + 13.;
        let edge = x + width - 13.;
        let title = Text("Food balance", "食物收支");
        self.text(title, indent, 169., 18., GOLD);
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
            self.text(label, indent, y, 15., SOFT);
            self.right(
                &value,
                edge,
                y - 1.,
                17.,
                if i == 0 || count == 0 {
                    INK
                } else if count > 0 {
                    GREEN
                } else {
                    0xf0ac85
                },
            );
        }
        line(indent, 386., edge, 386., EDGE);
        self.text(
            if current {
                Text("In store", "当前库存")
            } else {
                Text("Closing stock", "结余库存")
            },
            indent,
            395.,
            17.,
            GOLD,
        );
        self.right(&day.closing().to_string(), edge, 390., 23., GOLD);
    }
    fn duty_card(
        &self,
        label: Text,
        details: &str,
        x: f32,
        y: f32,
        w: f32,
        selected: bool,
        available: bool,
        paused: bool,
    ) {
        fill(
            x,
            y,
            w,
            44.,
            if selected { 0x3b4f41 } else { 0x1c3839 },
            255,
        );
        if selected {
            fill(x, y, 3., 44., GOLD, 255);
        }
        self.text(
            label,
            x + 12.,
            y + 4.,
            17.,
            if selected {
                GOLD
            } else if available {
                INK
            } else {
                SOFT
            },
        );
        if paused {
            fill(x + w - 5., y + 5., 3., 34., 0xffbc8c, 255);
        }
        self.txt(
            details,
            x + 12.,
            y + 25.,
            13.,
            if paused { 0xffbc8c } else { SOFT },
        );
    }
    fn duty_effect(&self, g: &Game, hunter: usize, duty: Duty, editing: bool) -> String {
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
            Duty::Guard if g.pride.cub && g.pride.cub_fed < 18 => Text(
                "Defends · lowers raid risk · auto meals: 2 growth",
                "迎战降遇袭 · 自动用餐成长2点",
            ),
            Duty::Guard => Text("Defends raids · lowers risk", "自主迎战 · 降低遇袭概率"),
            Duty::Idle => Text("Available for assignment", "可随时改派"),
            Duty::Forage => unreachable!(),
        }
        .get(self.zh)
        .to_owned()
    }
    fn deeds(&self, a: &App) {
        let w = self.width;
        let start = a.choice.saturating_sub(4).min(5);
        self.text(
            Text("MARKS LEFT ON THE WILD", "留在旷野的印记"),
            34.,
            123.,
            23.,
            GOLD,
        );
        self.right(
            &format!(
                "{} / 10",
                a.game.achievements.iter().filter(|b| **b).count()
            ),
            w - 35.,
            130.,
            18.,
            INK,
        );
        for i in start..(start + 5).min(10) {
            let y = 167. + (i - start) as f32 * 51.;
            let (name, desc) = ACHIEVEMENTS[i];
            self.option(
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
            self.text(desc, 59., y + 32., 13., SOFT);
        }
    }
    fn settings(&self, a: &App) {
        self.shell(
            Text("SETTINGS", "设置"),
            Text("MAKE YOURSELF AT HOME", "按你的方式探索"),
        );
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
        ];
        let labels = [
            Text("Language", "语言"),
            Text("Music", "音乐"),
            Text("Sound effects", "音效"),
            Text("Visual quality", "画质"),
            Text("Camera sensitivity", "镜头灵敏度"),
            Text("Invert camera vertical", "反转镜头纵向"),
            Text("Difficulty", "难度"),
        ];
        for i in 0..7 {
            self.option(
                labels[i],
                Some(&values[i]),
                34.,
                92. + i as f32 * 43.,
                self.width - 68.,
                a.choice == i,
            );
        }
        self.text(
            Text(
                "Story: gentler damage. Wild: tougher encounters.",
                "故事：降低伤害。荒野：更艰难的遭遇。",
            ),
            34.,
            401.,
            14.,
            SOFT,
        );
        self.chip("A", Text("Change", "切换"), 34., 450.);
        self.chip(
            "B",
            Text("Save & return", "保存并返回"),
            self.width - 178.,
            450.,
        );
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
                Text(
                    "Left stick moves; right stick or L1/R1 turns the camera. L3 centers the view. L2 stalks.",
                    "左摇杆移动；右摇杆或L1/R1转镜头，L3回正。按住L2潜行接近。",
                ),
            ),
            (
                Text("02  Make your move", "02  把握时机"),
                Text(
                    "Hold A to bite. Forward + B jumps. B alone or back + B dodges back; left/right + B sidesteps. Dodge, then counter.",
                    "按住A连续扑咬。向前+B跳跃；单按B或向后+B后撤，左右+B侧闪。避开攻击，再趁收招反击。",
                ),
            ),
            (
                Text("03  Bring it home", "03  带回家园"),
                Text(
                    "X collects, drinks, eats or leaves scent as prompted. Cubs eat shared food automatically. Assign hunters in the Pride journal.",
                    "X 收集、饮水、进食或留下气味，以现场提示为准。幼崽自动消耗共享食物。在狮群页给猎手排班。",
                ),
            ),
            (
                Text("04  Leave your mark", "04  留下足迹"),
                Text(
                    "Y interrupts all animals. Predators at 50 HP or less retreat, except the Ridge King; herbivores take double damage for 6s. Roar to call an ambush or claim cleared stones.",
                    "Y打断所有动物；除赤岩之王外，生命不高于50的食肉动物撤离，食草动物6秒内受伤害翻倍。吼叫还可召集合围、宣示领地。",
                ),
            ),
        ];
        let mut y = 86.;
        for (title, body) in rows {
            self.text(title, 34., y, 21., GOLD);
            self.wrap(body.get(self.zh), 34., y + 31., 16., self.width - 68., INK);
            y += 85.;
        }
        self.chip("B", Text("Return", "返回"), 34., 451.);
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
impl Drop for Ui {
    fn drop(&mut self) {
        unsafe {
            r::UnloadFont(self.latin);
            r::UnloadFont(self.han);
            r::UnloadTexture(self.cover);
            if let Some((_, tex)) = self.story {
                r::UnloadTexture(tex);
            }
        }
    }
}
