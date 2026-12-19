use crate::game::Game;
use serde::{Deserialize, Serialize};
use std::{f32::consts::TAU, fs, io, ops::RangeInclusive, path::Path};

pub const SAVE_SCHEMA: u32 = 2;
pub const VIEW_PITCH: RangeInclusive<f32> = 0.12..=0.92;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub zh: bool,
    pub music: bool,
    pub sound: bool,
    pub quality: u32,
    pub sensitivity: f32,
    pub invert_y: bool,
    pub difficulty: u32,
    pub hud_controls: bool,
    pub radar_map: bool,
}
impl Default for Settings {
    fn default() -> Self {
        let zh = std::env::var("GIZLET_LANG")
            .or_else(|_| std::env::var("LANG"))
            .unwrap_or_default()
            .starts_with("zh");
        Self {
            zh,
            music: true,
            sound: true,
            quality: 1,
            sensitivity: 1.,
            invert_y: false,
            difficulty: 1,
            hud_controls: false,
            radar_map: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SavedView {
    pub yaw: f32,
    pub pitch: f32,
}

impl SavedView {
    fn read_optional<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Option<Self>, D::Error> {
        // Camera metadata can be discarded independently of journey progress.
        let value = serde_json::Value::deserialize(input)?;
        Ok(serde_json::from_value::<Self>(value)
            .ok()
            .filter(|view| view.yaw.is_finite() && VIEW_PITCH.contains(&view.pitch))
            .map(|view| Self {
                yaw: view.yaw % TAU,
                ..view
            }))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveData {
    pub schema: u32,
    pub settings: Settings,
    pub game: Option<Game>,
    #[serde(
        default,
        deserialize_with = "SavedView::read_optional",
        skip_serializing_if = "Option::is_none"
    )]
    pub view: Option<SavedView>,
}
impl Default for SaveData {
    fn default() -> Self {
        Self {
            schema: SAVE_SCHEMA,
            settings: Settings::default(),
            game: None,
            view: None,
        }
    }
}

#[derive(Deserialize)]
struct LegacyFoodSave {
    game: Option<LegacyFoodGame>,
}

#[derive(Deserialize)]
struct LegacyFoodGame {
    player: LegacyFoodPlayer,
}

#[derive(Deserialize)]
struct LegacyFoodPlayer {
    #[serde(default)]
    food: u32,
}

impl SaveData {
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() > 512 * 1024 {
            return Err("Save is too large".into());
        }
        let mut value: Self = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        if !matches!(value.schema, 1 | SAVE_SCHEMA) {
            return Err("Unsupported save version".into());
        }
        if value.settings.quality > 2
            || value.settings.difficulty > 2
            || !value.settings.sensitivity.is_finite()
            || !(0.4..=2.5).contains(&value.settings.sensitivity)
        {
            return Err("Invalid settings".into());
        }
        if value.schema == 1 {
            let old: LegacyFoodSave = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
            if let (Some(game), Some(old)) = (&mut value.game, old.game) {
                if old.player.food > 12 + game.player.skills[2].min(5) * 2 {
                    return Err("Invalid food count".into());
                }
                game.pride.stores = game
                    .pride
                    .stores
                    .checked_add(old.player.food)
                    .ok_or_else(|| "Invalid food count".to_owned())?;
            }
            value.schema = SAVE_SCHEMA;
        }
        if let Some(game) = &mut value.game {
            game.migrate_drought();
            for a in &mut game.animals {
                if a.max_health == 0. {
                    let legacy_cap = match a.species {
                        crate::game::Species::Elephant => 780.,
                        crate::game::Species::Giraffe => 520.,
                        _ => 0.,
                    };
                    if a.health > a.health_cap() && a.health <= legacy_cap {
                        a.health = a.health_cap();
                    }
                }
                if game.chapter == 5 && a.id == 152 && a.health > 28. && a.health <= 34. {
                    a.health = 28.;
                }
            }
            if game.campaign.food_mission == Some(2) && game.chapter != 10 {
                game.campaign.food_mission = None;
            }
            if !game.validate() {
                return Err("Invalid game state".into());
            }
            game.migrate_campaign();
            game.relocate_saved_landmark_animals();
            game.sync_story();
            game.normalize_final_hunt();
            game.place_patrols();
            game.fit_boundaries();
            game.normalize_duties();
            game.normalize_field_actors();
            game.sync_food_log();
        }
        Ok(value)
    }
    pub fn load(path: &Path) -> Result<Self, String> {
        let meta = fs::metadata(path).map_err(|e| e.to_string())?;
        if meta.len() > 512 * 1024 {
            return Err("Save is too large".into());
        }
        Self::decode(&fs::read(path).map_err(|e| e.to_string())?)
    }
    pub fn load_checkpoint(path: &Path) -> Result<Self, String> {
        let mut error = None;
        for candidate in [path.to_path_buf(), path.with_extension("backup.json")] {
            match candidate.try_exists() {
                Ok(false) => {}
                Ok(true) => match Self::load(&candidate) {
                    Ok(data) => return Ok(data),
                    Err(message) => error = Some(message),
                },
                Err(e) => error = Some(e.to_string()),
            }
        }
        error.map_or_else(|| Ok(Self::default()), Err)
    }
    pub fn write(&self, path: &Path) -> io::Result<()> {
        let bytes = serde_json::to_vec(self).map_err(io::Error::other)?;
        Self::decode(&bytes).map_err(io::Error::other)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("tmp");
        {
            use std::io::Write;
            let mut file = fs::File::create(&tmp)?;
            file.write_all(&bytes)?;
            file.sync_all()?;
        }
        // Keep the last known-good save. A malformed file is preserved separately.
        if path.exists() {
            if Self::load(path).is_ok() {
                fs::copy(path, path.with_extension("backup.json"))?;
            } else {
                fs::copy(path, path.with_extension("unreadable.json"))?;
            }
        }
        fs::rename(tmp, path)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn illustrated_save_bits_keep_the_ending_and_choices_after_the_return_scene_is_removed() {
        use crate::content::STORY_SCENES;
        let mut game = Game::new(1);
        game.chapter = 24;
        game.boss_dead = true;
        game.territories = [true; 3];
        game.campaign.scenes_seen = (1 << 9) | (1 << 13) | (1 << 14) | (1 << 15) | (1 << 16);
        assert!(game.campaign.valid());
        let save = SaveData {
            game: Some(game),
            ..Default::default()
        };
        let game = SaveData::decode(&serde_json::to_vec(&save).unwrap())
            .unwrap()
            .game
            .unwrap();
        assert_eq!(game.campaign.scenes_seen, (1 << 14) | (1 << 15) | (1 << 16));
        for (chapter, id) in [(23, 14), (11, 15), (19, 16)] {
            assert_eq!(
                STORY_SCENES
                    .iter()
                    .find(|s| s.chapter == chapter)
                    .unwrap()
                    .id,
                id
            );
        }
        assert!(!STORY_SCENES.iter().any(|s| s.chapter == 22));
        assert!(!STORY_SCENES.iter().any(|s| s.chapter == 16));
    }
    #[test]
    fn geography_migration_merges_water_discoveries_once_and_preserves_rewards() {
        for known in [[true, false], [false, true], [true, true]] {
            let mut game = Game::new(1);
            game.discoveries[1] = known[0];
            game.discoveries[2] = known[1];
            game.achievements[4] = true;
            let mut json = serde_json::to_value(SaveData {
                game: Some(game),
                ..Default::default()
            })
            .unwrap();
            json["game"]["campaign"]
                .as_object_mut()
                .unwrap()
                .remove("geography");
            let mut save = SaveData::decode(&serde_json::to_vec(&json).unwrap()).unwrap();
            let game = save.game.as_mut().unwrap();
            assert!(game.discoveries[1]);
            assert!(!game.discoveries[2]);
            assert!(game.achievements[4]);
            game.discoveries[2] = true;
            let again = SaveData::decode(&serde_json::to_vec(&save).unwrap()).unwrap();
            assert!(again.game.unwrap().discoveries[2]);
        }
    }

    #[test]
    fn saved_pride_guard_moves_to_thorn_ground_without_healing_or_repaying_food() {
        use crate::{
            campaign::WaterPact,
            content::*,
            game::{Animal, Species},
            math::V2,
        };
        for old in [
            V2::new(-21., -45.),
            WEST_BOUNDARY + V2::new(5., 3.),
            V2::new(-13., -78.),
        ] {
            let mut game = Game::new(1);
            game.chapter = 17;
            game.sync_story();
            game.campaign.pact = WaterPact::Separate;
            game.campaign.food_missions_done = 7;
            let mut guard = Animal::new(120, Species::Nomad, old, 0.);
            guard.health = 61.;
            game.animals.push(guard);
            let stock = game.pride.stores;
            let save = SaveData {
                game: Some(game),
                ..Default::default()
            };
            let loaded = SaveData::decode(&serde_json::to_vec(&save).unwrap()).unwrap();
            let game = loaded.game.as_ref().unwrap();
            let guard = game.animals.iter().find(|a| a.id == 120).unwrap();
            assert!(guard.pos.dist(THORN_HUNT_GROUND) < 8.);
            assert!(guard.pos.z > SPRING.z + 25.);
            assert_eq!(guard.health, 61.);
            assert_eq!(game.pride.stores, stock);
            let again = SaveData::decode(&serde_json::to_vec(&loaded).unwrap()).unwrap();
            let second = again.game.unwrap();
            assert_eq!(
                second.animals.iter().find(|a| a.id == 120).unwrap().pos,
                guard.pos
            );
        }
    }
    #[test]
    fn settled_separate_border_keeps_the_thorn_route_secured_on_reload() {
        let mut game = Game::new(1);
        game.chapter = 20;
        game.campaign.geography = 1;
        game.campaign.pact = crate::campaign::WaterPact::Separate;
        game.territories[2] = true;
        game.pride.stores = 12;
        let loaded = SaveData::decode(
            &serde_json::to_vec(&SaveData {
                game: Some(game),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap()
        .game
        .unwrap();
        assert!(loaded.wild.secured[0]);
        assert!(!loaded.wild.secured[2]);
        assert_eq!(loaded.pride.stores, 0);
        assert_eq!(loaded.campaign.stolen_food, 12);
        assert_eq!(loaded.chapter, 20);
    }

    #[test]
    fn round_trip_preserves_campaign_and_pride() {
        let mut save = SaveData {
            game: Some(Game::showcase("pride")),
            ..Default::default()
        };
        save.settings.zh = true;
        save.settings.radar_map = true;
        let encoded = serde_json::to_vec(&save).unwrap();
        let decoded = SaveData::decode(&encoded).unwrap();
        let g = decoded.game.unwrap();
        assert_eq!(g.chapter, 12);
        assert!(g.pride.cub);
        assert_eq!(g.pride.cub_fed, 8);
        assert!(decoded.settings.zh);
        assert!(decoded.settings.radar_map);
    }
    #[test]
    fn saves_without_radar_setting_keep_it_disabled() {
        let decoded = SaveData::decode(br#"{"schema":2,"settings":{},"game":null}"#).unwrap();
        assert!(!decoded.settings.radar_map);
    }
    #[test]
    fn southern_den_save_migration_keeps_damage_rewards_and_ford_progress() {
        use crate::{
            campaign::FORD_GUARDS,
            content::*,
            game::{Animal, Species},
            math::V2,
        };
        for chapter in [10, 24] {
            let mut g = Game::new(1);
            g.chapter = chapter;
            g.story.chapter = chapter;
            g.campaign.geography = 2;
            g.wild.dens_seen = [true; 3];
            g.wild.secured[2] = true;
            g.pride.stores = 12;
            g.animals.clear();
            for (id, home, hp) in [
                (210, V2::new(56., 5.), 42.),
                (211, V2::new(59., 0.), 0.),
                (220, V2::new(14., -53.), 71.),
            ] {
                let mut a = Animal::new(id, Species::Nomad, home, 0.);
                a.health = hp;
                g.animals.push(a);
            }
            let decode = |g| {
                SaveData::decode(
                    &serde_json::to_vec(&SaveData {
                        game: Some(g),
                        ..Default::default()
                    })
                    .unwrap(),
                )
                .unwrap()
                .game
                .unwrap()
            };
            let loaded = decode(g);
            assert_eq!(loaded.campaign.geography, 4);
            assert_eq!(loaded.pride.stores, 12);
            assert!(loaded.wild.secured[2]);
            let reed = loaded
                .animals
                .iter()
                .find(|a| a.id == if chapter == 10 { FORD_GUARDS[0] } else { 210 })
                .unwrap();
            assert_eq!(reed.health, 42.);
            assert!(
                reed.home
                    .dist(if chapter == 10 { STONES[1] } else { REED_DEN })
                    < 8.
            );
            let down = loaded
                .animals
                .iter()
                .find(|a| a.id == if chapter == 10 { FORD_GUARDS[1] } else { 211 })
                .unwrap();
            assert!(!down.alive());
            assert!(
                loaded
                    .animals
                    .iter()
                    .any(|a| a.id == 220 && a.health == 71. && a.home.dist(ASH_DEN) < 8.)
            );
            let homes: Vec<_> = loaded.animals.iter().map(|a| (a.id, a.home)).collect();
            let again = decode(loaded);
            assert!(homes.iter().all(|(id, home)| {
                again
                    .animals
                    .iter()
                    .any(|a| a.id == *id && a.home.dist(*home) < 0.001)
            }));
            assert_eq!(again.pride.stores, 12);
        }
    }
    #[test]
    fn restoring_keeps_the_ravine_guards_and_moves_the_roaming_patrol_once() {
        use crate::{content::CUB, math::V2};

        let mut g = Game::default();
        g.chapter = 6;
        g.animals.push(crate::game::Animal::new(
            4,
            crate::game::Species::Hyena,
            CUB + V2::new(-4., -2.),
            0.,
        ));
        g.animals.push(crate::game::Animal::new(
            5,
            crate::game::Species::Hyena,
            CUB + V2::new(4., 2.),
            0.,
        ));
        g.pride.cub = true;
        g.pride.stores = 2;
        let original_guards = [4, 5].map(|id| g.animals.iter().find(|a| a.id == id).unwrap().home);
        let patrol = g.animals.iter_mut().find(|a| a.id == 11).unwrap();
        patrol.home = V2::new(70.68, -24.89);
        patrol.pos = patrol.home;
        patrol.health = 72.;
        patrol.alert = 6.;
        g.story.chapter = 6;
        let save = SaveData {
            game: Some(g),
            ..Default::default()
        };
        let decoded = SaveData::decode(&serde_json::to_vec(&save).unwrap()).unwrap();
        let g = decoded.game.as_ref().unwrap();
        let patrol = g.animals.iter().find(|a| a.id == 11).unwrap();
        assert!(patrol.home.dist(CUB) > 14.);
        assert_eq!(patrol.pos, V2::new(70.68, -24.89));
        assert_eq!((patrol.health, patrol.alert), (72., 0.));
        assert_eq!(
            [4, 5].map(|id| g.animals.iter().find(|a| a.id == id).unwrap().home),
            original_guards
        );
        assert_eq!((g.chapter, g.pride.cub, g.pride.stores), (6, true, 2));
        let twice = SaveData::decode(&serde_json::to_vec(&decoded).unwrap())
            .unwrap()
            .game
            .unwrap();
        assert_eq!(
            twice.animals.iter().find(|a| a.id == 11).unwrap().pos,
            patrol.pos
        );
    }
    #[test]
    fn spring_chapter_save_redirects_live_guards_without_moving_them() {
        use crate::{
            content::SPRING_BANK,
            game::{Animal, Species},
            math::V2,
        };
        let mut game = Game::new(1);
        game.chapter = 15;
        game.story.chapter = 15;
        let previous_bank = V2::new(-8.5, -40.);
        let live_pos = previous_bank + V2::new(3., 1.);
        let mut live = Animal::new(140, Species::Hyena, previous_bank + V2::new(0., -4.), 0.);
        live.pos = live_pos;
        let mut defeated = Animal::new(141, Species::Hyena, previous_bank + V2::new(0., 4.), 0.);
        defeated.health = 0.;
        defeated.corpse = 30.;
        game.animals.extend([live, defeated.clone()]);
        let save = SaveData {
            game: Some(game),
            ..SaveData::default()
        };
        let game = SaveData::decode(&serde_json::to_vec(&save).unwrap())
            .unwrap()
            .game
            .unwrap();
        let live = game.animals.iter().find(|a| a.id == 140).unwrap();
        assert_eq!(live.pos, live_pos);
        assert_eq!(live.arrival, Some(SPRING_BANK + V2::new(0., -4.)));
        let corpse = game.animals.iter().find(|a| a.id == 141).unwrap();
        assert_eq!(corpse.pos, defeated.pos);
        assert_eq!(corpse.corpse, defeated.corpse);
    }
    #[test]
    fn malformed_and_future_saves_are_rejected() {
        assert!(SaveData::decode(b"{").is_err());
        let s = SaveData {
            schema: 4,
            ..Default::default()
        };
        assert!(SaveData::decode(&serde_json::to_vec(&s).unwrap()).is_err());
        let mut s = SaveData {
            game: Some(Game::default()),
            ..Default::default()
        };
        s.game.as_mut().unwrap().player.pos.x = 9000.;
        assert!(SaveData::decode(&serde_json::to_vec(&s).unwrap()).is_err());
    }
    #[test]
    fn bad_or_missing_camera_metadata_does_not_discard_journey_progress() {
        let view = SavedView {
            yaw: -1.5,
            pitch: 0.63,
        };
        let mut value = serde_json::to_value(SaveData {
            game: Some(Game::showcase("pride")),
            view: Some(view),
            ..Default::default()
        })
        .unwrap();
        let read =
            |v: &serde_json::Value| SaveData::decode(&serde_json::to_vec(v).unwrap()).unwrap();
        assert_eq!(read(&value).view, Some(view));
        for invalid in [
            serde_json::json!({"yaw": "left", "pitch": 0.63}),
            serde_json::json!({"yaw": 0.4, "pitch": 4}),
        ] {
            value["view"] = invalid;
            let restored = read(&value);
            assert_eq!(restored.view, None);
            assert_eq!(restored.game.unwrap().chapter, 12);
        }
        value.as_object_mut().unwrap().remove("view");
        assert_eq!(read(&value).game.unwrap().chapter, 12);
    }
    #[test]
    fn unrelated_save_fields_do_not_change_progress_or_rewards() {
        let mut save = serde_json::to_value(SaveData {
            game: Some(Game::new(1)),
            ..Default::default()
        })
        .unwrap();
        save["game"]["contracts"] =
            serde_json::json!([{"kind":0,"start":0,"target":1,"reward":100,"claimed":false}]);
        save["game"]["contract_day"] = serde_json::json!(19);
        save["game"]["stats"]["contracts"] = serde_json::json!(50);
        let game = SaveData::decode(&serde_json::to_vec(&save).unwrap())
            .unwrap()
            .game
            .unwrap();
        assert_eq!(game.player.xp, 0);
        let value = serde_json::to_value(game).unwrap();
        assert!(value.get("contracts").is_none() && value["stats"].get("contracts").is_none());
    }
    #[test]
    fn old_pack_and_den_food_merge_once_without_losing_meals() {
        let mut save = serde_json::to_value(SaveData {
            game: Some(Game::new(1)),
            ..Default::default()
        })
        .unwrap();
        save["schema"] = 1.into();
        save["game"]["player"]["food"] = 12.into();
        save["game"]["pride"]["stores"] = 15.into();
        let decoded = SaveData::decode(&serde_json::to_vec(&save).unwrap()).unwrap();
        assert_eq!(decoded.schema, SAVE_SCHEMA);
        let game = decoded.game.as_ref().unwrap();
        assert_eq!(game.pride.stores, 27);
        assert_eq!(game.food_space(), 0); // Imported surplus remains usable.

        let encoded = serde_json::to_value(decoded).unwrap();
        assert!(encoded["game"]["player"].get("food").is_none());
        let game = SaveData::decode(&serde_json::to_vec(&encoded).unwrap())
            .unwrap()
            .game
            .unwrap();
        assert_eq!(game.pride.stores, 27);
    }
    #[test]
    fn atomic_save_keeps_previous_valid_checkpoint() {
        let dir = std::env::temp_dir().join(format!("savanna-save-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("journey.json");
        let mut s = SaveData {
            game: Some(Game::default()),
            ..Default::default()
        };
        s.write(&path).unwrap();
        s.game.as_mut().unwrap().chapter = 3;
        s.write(&path).unwrap();
        assert_eq!(SaveData::load(&path).unwrap().game.unwrap().chapter, 3);
        assert_eq!(
            SaveData::load(&path.with_extension("backup.json"))
                .unwrap()
                .game
                .unwrap()
                .chapter,
            0
        );
        // Recovery works when the latest file is damaged or absent.
        fs::write(&path, br#"{"schema":99,"settings":{},"game":null}"#).unwrap();
        let recovered = SaveData::load_checkpoint(&path).unwrap();
        assert_eq!(recovered.game.as_ref().unwrap().chapter, 0);
        recovered.write(&path).unwrap();
        fs::remove_file(&path).unwrap();
        assert_eq!(
            SaveData::load_checkpoint(&path)
                .unwrap()
                .game
                .unwrap()
                .chapter,
            0
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
