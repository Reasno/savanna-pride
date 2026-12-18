use crate::{content::*, game::Game, math::V2, pride::HUNTERS};

pub(crate) const RETURN_ORDER: [usize; 4] = [3, 2, 1, 0];
pub(crate) const RETURN_RUN_SPEED: f32 = 18.;

impl Game {
    pub(crate) fn return_staging(&self) -> bool {
        self.boss_dead
            && matches!(self.chapter, 21 | 22)
            && (0..4).any(|member| {
                self.hunter_available(member)
                    && self.campaign.return_talks & (1 << member) == 0
                    && self
                        .hunter_position(member)
                        .dist(self.return_hunter_site(member))
                        >= 3.
            })
    }

    pub(crate) fn return_hunter_site(&self, member: usize) -> V2 {
        match member {
            3 => V2::new(-56., -50.),
            2 if self.campaign.pact == crate::campaign::WaterPact::Shared => V2::new(-57.5, -24.),
            2 => V2::new(-20., -9.),
            1 => V2::new(-6., -25.),
            _ => V2::new(13.5, 3.),
        }
    }

    pub(crate) fn stage_return_hunters(&mut self, dt: f32, world: &crate::world::World) {
        let access = self.access();
        for member in 0..4 {
            if self.campaign.return_speaker == Some(member as u8) {
                continue;
            }
            let body = crate::world::Body::LION.scaled(if member == 0 {
                0.86
            } else {
                crate::game::Companion::scale(member)
            });
            let site = if self.chapter == 23 || self.campaign.return_talks & (1 << member) != 0 {
                crate::pride::hunter_home(member)
            } else {
                self.return_hunter_site(member)
            };
            let site = if self.chapter == 23 {
                world.rest_site(site, body, access)
            } else {
                world.resolve_body(site, 0., body)
            };
            let (pos, yaw, speed, phase, nav) = if member == 0 {
                let p = &mut self.pride;
                (
                    &mut p.pos,
                    &mut p.yaw,
                    &mut p.speed,
                    &mut p.stride_phase,
                    &mut p.navigation,
                )
            } else {
                let c = &mut self.pride.companions[member - 1];
                (
                    &mut c.pos,
                    &mut c.yaw,
                    &mut c.speed,
                    &mut c.stride_phase,
                    &mut c.navigation,
                )
            };
            let before = *pos;
            if dt > 0. {
                let travel_speed = if self.boss_dead
                    && matches!(self.chapter, 21 | 22)
                    && self.campaign.return_talks & (1 << member) == 0
                {
                    RETURN_RUN_SPEED
                } else {
                    7.5
                };
                (*pos, *yaw) = world.navigate(
                    access,
                    nav,
                    before,
                    *yaw,
                    site,
                    (dt * travel_speed).min(before.dist(site)),
                    body,
                    dt,
                    |_| true,
                );
                *speed = pos.dist(before) / dt;
                crate::gait::advance(phase, "lioness", *speed, dt, 0.86, false);
            }
        }
    }

    pub(crate) fn return_hunter_ready(&self, member: usize) -> bool {
        self.pending_return_hunter() == Some(member)
            && self.player.movement_action_idle()
            && self
                .hunter_position(member)
                .dist(self.return_hunter_site(member))
                < 3.
            && self.player.pos.dist(self.return_hunter_site(member)) < 6.
            && self.player.pos.dist(self.hunter_position(member)) < 4.
    }

    pub(crate) fn stage_pride_at_camp(&mut self, dt: f32, world: &crate::world::World) {
        let access = self.access();
        for member in 0..4 {
            let home = crate::pride::hunter_home(member);
            let body = crate::world::Body::LION.scaled(if member == 0 {
                0.86
            } else {
                crate::game::Companion::scale(member)
            });
            let (pos, yaw, speed, phase, nav) = if member == 0 {
                let p = &mut self.pride;
                (
                    &mut p.pos,
                    &mut p.yaw,
                    &mut p.speed,
                    &mut p.stride_phase,
                    &mut p.navigation,
                )
            } else {
                let c = &mut self.pride.companions[member - 1];
                (
                    &mut c.pos,
                    &mut c.yaw,
                    &mut c.speed,
                    &mut c.stride_phase,
                    &mut c.navigation,
                )
            };
            let before = *pos;
            if dt > 0. {
                (*pos, *yaw) = world.navigate(
                    access,
                    nav,
                    before,
                    *yaw,
                    home,
                    (dt * 7.5).min(before.dist(home)),
                    body,
                    dt,
                    |_| true,
                );
                *speed = pos.dist(before) / dt;
                crate::gait::advance(phase, "lioness", *speed, dt, 0.86, false);
            }
        }
    }

    pub fn solo_final_battle(&self) -> bool {
        self.cub_killed()
            && (matches!(self.chapter, 20 | 21) || self.final_hunt_active() && self.chapter == 19)
    }

    pub(crate) fn hunter_position(&self, member: usize) -> V2 {
        if member == 0 {
            self.pride.pos
        } else {
            self.pride.companions[member - 1].pos
        }
    }

    pub(crate) fn pending_return_hunter(&self) -> Option<usize> {
        (self.chapter == 22 && self.campaign.return_speaker.is_none())
            .then(|| {
                RETURN_ORDER.into_iter().find(|&i| {
                    self.hunter_available(i) && self.campaign.return_talks & (1 << i) == 0
                })
            })
            .flatten()
    }

    pub(crate) fn return_talk_prompt(&self, member: usize) -> Text {
        [
            Text("X  Greet Sena · Head rub", "X  与塞娜蹭颊"),
            Text("X  Greet Nara · Head rub", "X  与纳拉蹭颊"),
            Text("X  Greet Imani · Head rub", "X  与伊玛妮蹭颊"),
            Text("X  Greet Kora · Head rub", "X  与科拉蹭颊"),
        ][member]
    }

    pub(crate) fn return_talk_words(&self, member: usize) -> Text {
        if self.cub_killed() {
            [
                Text(
                    "Sena brushes your mane. She says nothing of the ravine. You won alone, and a home still waits to be guarded.",
                    "塞娜轻蹭你的鬃毛，没有提沟谷里的事。你独自赢了，还有一个家要守住。",
                ),
                Text(
                    "Nara lets your cheek touch hers once, then returns to her sisters.",
                    "纳拉只让你碰了碰脸颊，就退回姊妹身旁。",
                ),
                Text(
                    "Imani meets your cheek without questions. Tomorrow the spring will still feed the pride.",
                    "伊玛妮迎上你的脸颊，没有多问。明天，泉边仍会养活全群。",
                ),
                Text(
                    "Kora rubs your neck, then turns at once to watch the trail behind.",
                    "科拉蹭过你的颈侧，随即转身，守住后方的兽道。",
                ),
            ][member]
        } else {
            [
                Text(
                    "Sena rubs your mane as at your first shared meal. After all this distance, you go home together.",
                    "塞娜蹭过你的鬃毛，像第一次分食时那样。走了这么远，你们终于一起回家。",
                ),
                Text(
                    "Nara presses her cheek to your neck. The cub saved in the ravine can sleep safely tonight.",
                    "纳拉把脸颊贴在你的颈侧。沟谷里救下的幼崽，今晚能安心睡了。",
                ),
                Text(
                    "Imani meets your cheek. Tomorrow on the hunting ground, you will strike together for the whole pride.",
                    "伊玛妮迎上你的脸颊。明天的猎场，你们仍要一同为全群出击。",
                ),
                Text(
                    "Kora rubs your neck, then turns to guard the trail behind. You lead everyone home; she holds the rear.",
                    "科拉蹭过你的颈侧，转身守住身后的兽道。你带大家回家，她守着退路。",
                ),
            ][member]
        }
    }

    pub(crate) fn start_return_talk(&mut self, member: usize) {
        if !self.return_hunter_ready(member) {
            return;
        }
        self.campaign.return_speaker = Some(member as u8);
        self.campaign.return_talk_clock = 4.5;
        let yaw = (self.player.pos - self.hunter_position(member)).angle();
        if member == 0 {
            self.pride.yaw = yaw;
            self.pride.speed = 0.;
        } else {
            self.pride.companions[member - 1].yaw = yaw;
            self.pride.companions[member - 1].speed = 0.;
        }
        self.player.attack = 0.;
        self.player.bite_origin = None;
        self.player.clear_movement_action();
        self.save_due = true;
    }

    pub(crate) fn perform_return_greeting(&mut self, dt: f32, world: &crate::world::World) {
        let member = self.campaign.return_speaker.unwrap() as usize;
        let mut yaw = if member == 0 {
            self.pride.yaw
        } else {
            self.pride.companions[member - 1].yaw
        };
        let hunter = self.hunter_position(member);
        if self.campaign.return_talk_clock > 4.4 {
            let scale = if member == 0 {
                0.86
            } else {
                crate::game::Companion::scale(member)
            };
            for offset in [
                0., 1., -1., 2., -2., 3., -3., 4., -4., 5., -5., 6., -6., 7., -7., 8.,
            ] {
                let candidate = yaw + offset * std::f32::consts::PI / 8.;
                let facing = V2::from_angle(candidate);
                let site = hunter + facing * 2.65 + V2::new(-facing.z, facing.x) * 0.18;
                if world.body_clear(
                    site,
                    candidate + std::f32::consts::PI,
                    crate::world::Body::LION,
                ) && world.body_clear(hunter, candidate, crate::world::Body::LION.scaled(scale))
                    && world.melee_clear(self.player.pos, site)
                {
                    yaw = candidate;
                    break;
                }
            }
            if member == 0 {
                self.pride.yaw = yaw;
            } else {
                self.pride.companions[member - 1].yaw = yaw;
            }
        }
        let facing = V2::from_angle(yaw);
        let site =
            self.hunter_position(member) + facing * 2.65 + V2::new(-facing.z, facing.x) * 0.18;
        let before = self.player.pos;
        let desired_yaw = yaw + std::f32::consts::PI;
        (self.player.pos, self.player.yaw) = world.move_body(
            before,
            desired_yaw,
            before + (site - before).unit() * (dt * 4.5).min(before.dist(site)),
            desired_yaw,
            crate::world::Body::LION,
        );
        self.player.speed = before.dist(self.player.pos) / dt;
        crate::gait::advance(
            &mut self.player.phase,
            "lion",
            self.player.speed,
            dt,
            1.,
            false,
        );
        self.stage_return_hunters(dt, world);
        if self.player.pos.dist(site) < 0.15 {
            self.tick_return_talk(dt);
        } else {
            self.campaign.return_talk_clock -= dt;
            if self.campaign.return_talk_clock <= 2.7 {
                self.campaign.return_speaker = None;
                self.campaign.return_talk_clock = 0.;
                self.save_due = true;
            }
        }
    }

    pub fn return_head_rub(&self, member: usize) -> f32 {
        if self.chapter != 22 || self.campaign.return_speaker != Some(member as u8) {
            return 0.;
        }
        let t = ((3.7 - self.campaign.return_talk_clock) / 3.7).clamp(0., 1.);
        (t * std::f32::consts::PI).sin() * (t * std::f32::consts::TAU).sin() * 0.22
    }

    pub fn roar_animation_progress(&self) -> Option<f32> {
        let duration = if self.chapter == 23 { 1.2 } else { 1.8 };
        (self.player.roar > 7. - duration)
            .then(|| ((7. - self.player.roar) / duration).clamp(0., 1.))
    }

    pub(crate) fn tick_return_talk(&mut self, dt: f32) {
        if self.chapter != 22 {
            return;
        }
        if let Some(member) = self.campaign.return_speaker {
            self.campaign.return_talk_clock = (self.campaign.return_talk_clock - dt).max(0.);
            if self.campaign.return_talk_clock == 0. {
                self.campaign.return_talks |= 1 << member;
                self.campaign.return_speaker = None;
                self.save_due = true;
            }
        }
    }

    pub(crate) fn return_caption(&self) -> Option<(Option<Text>, Text)> {
        let member = self.campaign.return_speaker? as usize;
        (self.chapter == 22 && member < 4)
            .then(|| (Some(HUNTERS[member]), self.return_talk_words(member)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        campaign::{Instinct, WaterPact},
        game::{Animal, Control, Species},
        pride::Duty,
        world::World,
    };

    #[test]
    fn return_stations_have_level_ground_for_both_bodies_and_every_contact_direction() {
        let world = World::new();
        let mut g = party(22, Instinct::Restraint);
        for (pact, member) in [
            (WaterPact::Shared, 3),
            (WaterPact::Shared, 2),
            (WaterPact::Separate, 2),
            (WaterPact::Shared, 1),
            (WaterPact::Shared, 0),
        ] {
            g.campaign.pact = pact;
            let p = g.return_hunter_site(member);
            let mut lo = crate::world::height(p);
            let mut hi = lo;
            for angle in 0..16 {
                let yaw = angle as f32 * std::f32::consts::TAU / 16.;
                let point = p + V2::from_angle(yaw) * 3.8;
                assert!(world.body_clear(p, yaw, crate::world::Body::LION));
                assert!(world.body_clear(point, yaw, crate::world::Body::LION));
                for radius in [1., 2., 3., 4., 5.] {
                    let h = crate::world::height(p + V2::from_angle(yaw) * radius);
                    lo = lo.min(h);
                    hi = hi.max(h);
                }
            }
            assert!(hi - lo < 0.8, "{pact:?}/{member}: {}", hi - lo);
        }
    }

    fn party(chapter: usize, instinct: Instinct) -> Game {
        let mut g = Game::new(1);
        g.chapter = chapter;
        g.campaign.instinct = instinct;
        g.campaign.pact = WaterPact::Shared;
        g.pride.recruited = true;
        g.campaign.nara_joined = true;
        g.campaign.sisters_joined = true;
        g.sync_story();
        g.animals.clear();
        g
    }

    #[test]
    fn victory_hold_starts_continuous_fast_routes_and_locks_stamina() {
        let world = World::new();
        for instinct in [Instinct::Restraint, Instinct::Threat] {
            for pact in [WaterPact::Shared, WaterPact::Separate] {
                let mut g = party(21, instinct);
                g.boss_dead = true;
                g.campaign.pact = pact;
                g.campaign.mainline_hold = crate::mainline::VICTORY_HOLD;
                g.player.pos = BOSS;
                g.player.stamina = 37.;
                g.player.hunger = 100.;
                for member in 0..4 {
                    let start = world.resolve_body(
                        BOSS + V2::new(
                            8. + (member % 2) as f32 * 6.,
                            5. + (member / 2) as f32 * 6.,
                        ),
                        0.,
                        crate::world::Body::LION,
                    );
                    if member == 0 {
                        g.pride.pos = start;
                    } else {
                        g.pride.companions[member - 1].pos = start;
                    }
                }
                let mut elapsed = 0.;
                let mut moved_during_hold = false;
                while g.return_staging() && elapsed < 10. {
                    let before: Vec<_> = (0..4).map(|i| g.hunter_position(i)).collect();
                    let holding = g.campaign.mainline_hold > 0.;
                    g.update(0.05, Control::default(), &world);
                    elapsed += 0.05;
                    assert_eq!(g.player.stamina, 0.);
                    for (member, before) in before.into_iter().enumerate() {
                        let distance = before.dist(g.hunter_position(member));
                        assert!(
                            distance <= RETURN_RUN_SPEED * 0.05 + 0.02,
                            "{instinct:?}/{pact:?}/{member}: {distance}"
                        );
                        moved_during_hold |= holding && distance > 0.05;
                    }
                }
                assert!(moved_during_hold);
                assert!(!g.return_staging(), "{instinct:?}/{pact:?}: {elapsed}");
                assert!(elapsed < 10.);
                assert!((0..4).all(|member| {
                    g.hunter_position(member).dist(g.return_hunter_site(member)) < 3.
                }));
                for _ in 0..80 {
                    g.update(0.05, Control::default(), &world);
                }
                assert!(g.player.stamina > 0.);
            }
        }
    }

    #[test]
    fn staging_lock_survives_drinking_and_reload_but_releases_at_the_stations() {
        let world = World::new();
        let mut g = party(22, Instinct::Restraint);
        g.boss_dead = true;
        g.player.pos = SPRING;
        g.player.hunger = 100.;
        g.player.stamina = 55.;
        g.pride.pos = BOSS;
        for c in &mut g.pride.companions {
            c.pos = BOSS;
        }
        g.update(
            0.05,
            Control {
                interact: true,
                ..Default::default()
            },
            &world,
        );
        assert_eq!(g.player.stamina, 0.);
        let save = crate::save::SaveData {
            game: Some(g),
            ..Default::default()
        };
        let mut g = crate::save::SaveData::decode(&serde_json::to_vec(&save).unwrap())
            .unwrap()
            .game
            .unwrap();
        assert_eq!(g.player.stamina, 0.);
        g.update(
            0.05,
            Control {
                sprint: true,
                jump: true,
                attack: true,
                movement: V2::new(1., 0.),
                ..Default::default()
            },
            &world,
        );
        assert_eq!(g.player.stamina, 0.);
        assert_eq!(g.player.attack, 0.);
        assert_eq!(g.player.jump, 0.);
        assert!(g.player.speed <= 4.5 + 0.01);
        for member in 0..4 {
            let site = g.return_hunter_site(member);
            if member == 0 {
                g.pride.pos = site;
            } else {
                g.pride.companions[member - 1].pos = site;
            }
        }
        g.update(0.05, Control::default(), &world);
        assert!(g.player.stamina > 0.);
        g.campaign.return_talks = 8;
        g.pride.companions[2].pos = CAMP;
        g.update(0.05, Control::default(), &world);
        assert!(
            g.player.stamina > 0.,
            "a greeted hunter returning home must not lock stamina again"
        );
    }

    #[test]
    fn older_victory_save_locks_stamina_before_the_first_update() {
        for chapter in [21, 22] {
            let mut g = party(chapter, Instinct::Restraint);
            g.boss_dead = true;
            g.player.stamina = 37.;
            if chapter == 21 {
                g.campaign.mainline_hold = crate::mainline::VICTORY_HOLD;
            }
            let save = crate::save::SaveData {
                game: Some(g),
                ..Default::default()
            };
            let g = crate::save::SaveData::decode(&serde_json::to_vec(&save).unwrap())
                .unwrap()
                .game
                .unwrap();
            assert!(g.return_staging());
            assert_eq!(g.player.stamina, 0.);
        }
    }

    #[test]
    fn staging_lock_does_not_affect_live_battles_or_the_camp_epilogue() {
        let world = World::with_solids(vec![]);
        for chapter in [21, 23, 24] {
            let mut g = party(chapter, Instinct::Restraint);
            g.boss_dead = chapter != 21;
            g.player.pos = V2::new(25., 30.);
            g.player.hunger = 100.;
            g.player.stamina = 50.;
            g.update(
                0.05,
                Control {
                    sprint: true,
                    movement: V2::new(1., 0.),
                    ..Default::default()
                },
                &world,
            );
            assert!(g.player.stamina > 0.);
            assert!(g.player.speed > 4.5);
        }
    }

    #[test]
    fn all_four_greetings_follow_reverse_join_order_and_persist() {
        for instinct in [Instinct::Restraint, Instinct::Threat] {
            let mut g = party(22, instinct);
            for (n, member) in RETURN_ORDER.into_iter().enumerate() {
                let site = g.return_hunter_site(member);
                g.player.pos = site;
                if member == 0 {
                    g.pride.pos = site;
                } else {
                    g.pride.companions[member - 1].pos = site;
                }
                assert_eq!(g.pending_return_hunter(), Some(member));
                assert_eq!(g.objective().unwrap().0, g.hunter_position(member));
                assert_eq!(g.context().1, g.return_talk_prompt(member).1);
                g.interact();
                assert_eq!(g.campaign.return_speaker, Some(member as u8));
                assert_eq!(g.mainline_scene_caption().unwrap().0, Some(HUNTERS[member]));
                g.interact();
                assert_eq!(g.campaign.return_talks.count_ones() as usize, n);
                g = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
                assert_eq!(g.campaign.return_speaker, Some(member as u8));
                g.tick_return_talk(5.);
                assert_eq!(g.progress(), ((n + 1) as u32, 4));
                g = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
            }
            assert!(g.pending_return_hunter().is_none());
            assert_eq!(g.progress(), (4, 4));
            assert!(g.story_guide().is_none());
        }
    }

    #[test]
    fn nearby_food_and_water_keep_their_x_action_when_closer() {
        let mut g = party(22, Instinct::Restraint);
        g.player.pos = g.return_hunter_site(3);
        g.pride.companions[2].pos = g.player.pos + V2::new(2., 0.);
        let mut prey = Animal::new(50, Species::Gazelle, g.player.pos, 0.);
        prey.health = 0.;
        prey.corpse = 30.;
        prey.food = 1;
        g.animals.push(prey);
        assert_eq!(g.context().1, "X  收集食物");
        g.interact();
        assert_eq!(g.campaign.return_talks, 0);
        assert_eq!(g.context().1, "X  与科拉蹭颊");
        g.player.pos = SPRING;
        g.pride.pos = SPRING + V2::new(2., 0.);
        assert_eq!(g.context().1, "X  饮水");
    }

    #[test]
    fn hunters_wait_at_scripted_sites_and_sena_unlocks_the_summit() {
        let world = World::new();
        for pact in [WaterPact::Shared, WaterPact::Separate] {
            let mut g = party(22, Instinct::Restraint);
            g.campaign.pact = pact;
            g.boss_dead = true;
            g.player.pos = BOSS;
            g.pride.pos = BOSS;
            for c in &mut g.pride.companions {
                c.pos = BOSS;
            }
            for _ in 0..1200 {
                g.update_pride(0.05, &world);
            }
            for member in 0..4 {
                assert!(
                    g.hunter_position(member).dist(g.return_hunter_site(member)) < 3.,
                    "member {member}: {:?}",
                    g.hunter_position(member)
                );
            }
            let stations: Vec<_> = (0..4).map(|i| g.hunter_position(i)).collect();
            g.player.pos = CAMP;
            for _ in 0..60 {
                g.update_pride(0.05, &world);
            }
            for member in 0..4 {
                assert!(g.hunter_position(member).dist(stations[member]) < 0.1);
            }
            g.player.pos = g.hunter_position(0);
            g.start_return_talk(0);
            assert!(
                g.campaign.return_speaker.is_none(),
                "Sena cannot be greeted first"
            );
            for member in RETURN_ORDER {
                g.player.pos = g.hunter_position(member);
                g.interact();
                assert_eq!(g.campaign.return_speaker, Some(member as u8));
                g.tick_return_talk(5.);
            }
            g.update(0.05, crate::game::Control::default(), &world);
            assert_eq!(g.chapter, 23);
            assert!(g.campaign.flagged);
            assert!(!g.context().1.contains("相聚"));
            assert_eq!(g.progress(), (1, 2));
            g.player.pos = crate::world::CAMP_SUMMIT;
            g.player.jump = 0.;
            g.player.jump_v = 0.;
            g.update(0.05, crate::game::Control::default(), &world);
            assert_eq!(g.chapter, 23);
            assert!(g.context().1.contains("狮吼"));
            g.player.roar = 0.;
            g.player.stamina = 100.;
            g.update(
                0.05,
                crate::game::Control {
                    roar: true,
                    ..Default::default()
                },
                &world,
            );
            assert_eq!(g.chapter, 23, "the roar plays before the ending");
            for _ in 0..30 {
                g.update(0.05, crate::game::Control::default(), &world);
            }
            assert_eq!(g.chapter, 24);
        }
    }

    #[test]
    fn final_roar_requires_grounded_summit_and_resumes_after_reload() {
        let world = World::new();
        let mut g = party(23, Instinct::Restraint);
        g.player.pos = CAMP;
        g.mainline_roar();
        assert_eq!(g.campaign.steps & 1, 0);
        g.player.pos = crate::world::CAMP_SUMMIT;
        g.player.jump = 0.1;
        g.mainline_roar();
        assert_eq!(g.campaign.steps & 1, 0);
        g.player.jump = 0.;
        g.player.stamina = 100.;
        g.update(
            0.05,
            crate::game::Control {
                roar: true,
                ..Default::default()
            },
            &world,
        );
        assert_eq!(g.chapter, 23);
        assert_eq!(g.campaign.steps & 1, 1);
        let save = crate::save::SaveData {
            game: Some(g),
            ..Default::default()
        };
        let mut g = crate::save::SaveData::decode(&serde_json::to_vec(&save).unwrap())
            .unwrap()
            .game
            .unwrap();
        for _ in 0..30 {
            g.update(0.05, crate::game::Control::default(), &world);
        }
        assert_eq!(g.chapter, 24);
        assert_eq!(g.stats.roars, 1);
    }

    #[test]
    fn shelter_side_greeting_recovers_without_locking_after_reload() {
        let world = World::new();
        let mut g = party(22, Instinct::Restraint);
        g.campaign.return_talks = 14;
        g.pride.pos = V2::new(-0.415, 4.684);
        g.player.pos = V2::new(-1.969, 7.250);
        g.start_return_talk(0);
        assert_eq!(g.campaign.return_speaker, None);
        for _ in 0..400 {
            g.update_pride(0.05, &world);
        }
        let site = g.return_hunter_site(0);
        assert!(g.pride.pos.dist(site) < 0.6);
        g.player.pos = site + V2::new(3.5, 0.);
        g.start_return_talk(0);
        assert_eq!(g.campaign.return_speaker, Some(0));
        for _ in 0..15 {
            g.update(0.05, crate::game::Control::default(), &world);
        }
        let save = crate::save::SaveData {
            game: Some(g),
            ..Default::default()
        };
        let mut g = crate::save::SaveData::decode(&serde_json::to_vec(&save).unwrap())
            .unwrap()
            .game
            .unwrap();
        for _ in 0..120 {
            g.update(0.05, crate::game::Control::default(), &world);
            if g.campaign.return_speaker.is_none() {
                break;
            }
        }
        assert!(g.campaign.return_speaker.is_none());
        assert!(g.chapter == 23 || g.campaign.return_talks == 14);
    }

    #[test]
    fn held_attack_and_jump_cannot_replace_the_final_roar() {
        let world = World::new();
        let mut g = party(23, Instinct::Restraint);
        g.player.pos = crate::world::CAMP_SUMMIT;
        g.player.stamina = 100.;
        let summit = g.player.pos;
        for frame in 0..30 {
            g.update(
                0.05,
                crate::game::Control {
                    roar: frame == 0,
                    attack: true,
                    jump: true,
                    movement: V2::new(1., 0.),
                    ..Default::default()
                },
                &world,
            );
            if g.chapter == 24 {
                break;
            }
            assert_eq!(g.player.attack, 0.);
            assert_eq!(g.player.jump, 0.);
            assert_eq!(g.player.pos, summit);
        }
        assert_eq!(g.chapter, 24);
        assert_eq!(g.stats.roars, 1);
    }

    #[test]
    fn greeting_approaches_finish_or_recover_from_every_side_of_each_station() {
        let world = World::new();
        for pact in [WaterPact::Shared, WaterPact::Separate] {
            for (order, member) in RETURN_ORDER.into_iter().enumerate() {
                for direction in 0..8 {
                    let mut g = party(22, Instinct::Restraint);
                    g.campaign.pact = pact;
                    g.campaign.return_talks = RETURN_ORDER[..order]
                        .iter()
                        .fold(0, |mask, i| mask | (1 << i));
                    let site = g.return_hunter_site(member);
                    if member == 0 {
                        g.pride.pos = site;
                    } else {
                        g.pride.companions[member - 1].pos = site;
                    }
                    g.player.pos = world.resolve_body(
                        site + V2::from_angle(direction as f32 * std::f32::consts::TAU / 8.) * 3.5,
                        0.,
                        crate::world::Body::LION,
                    );
                    if !g.return_hunter_ready(member) {
                        continue;
                    }
                    g.interact();
                    for _ in 0..160 {
                        g.update(0.05, crate::game::Control::default(), &world);
                        if g.campaign.return_speaker.is_none() {
                            break;
                        }
                    }
                    assert_eq!(
                        g.campaign.return_speaker, None,
                        "{pact:?}/{member}/{direction}: {:?}",
                        g.player.pos
                    );
                    if g.campaign.return_talks & (1 << member) == 0 {
                        assert_eq!(g.pending_return_hunter(), Some(member));
                    }
                }
            }
        }
    }

    #[test]
    fn scripted_greetings_make_contact_and_finish_at_every_station() {
        let world = World::new();
        for pact in [WaterPact::Shared, WaterPact::Separate] {
            let mut g = party(22, Instinct::Restraint);
            g.campaign.pact = pact;
            g.boss_dead = true;
            for member in RETURN_ORDER {
                let site = g.return_hunter_site(member);
                if member == 0 {
                    g.pride.pos = site;
                } else {
                    g.pride.companions[member - 1].pos = site;
                }
                g.player.pos = site + V2::new(3.5, 0.);
                g.interact();
                assert_eq!(g.campaign.return_speaker, Some(member as u8));
                let mut touched = false;
                let mut turned_head = false;
                for _ in 0..160 {
                    g.update(
                        0.05,
                        crate::game::Control {
                            movement: V2::new(1., 0.),
                            attack: true,
                            ..Default::default()
                        },
                        &world,
                    );
                    touched |= g.player.pos.dist(g.hunter_position(member)) < 2.75;
                    turned_head |= g.return_head_rub(member).abs() > 0.05;
                    if g.campaign.return_speaker.is_none() {
                        break;
                    }
                }
                assert!(touched, "{pact:?}/{member}: contact");
                assert!(turned_head, "{pact:?}/{member}: head movement");
                assert_eq!(g.campaign.return_speaker, None);
                assert_ne!(g.campaign.return_talks & (1 << member), 0);
            }
            assert_eq!(g.chapter, 23);
            for _ in 0..300 {
                g.update_pride(0.05, &world);
            }
            assert!((0..4).all(|member| g.hunter_resting(member)));
        }
    }

    #[test]
    fn interrupted_summit_roar_requires_a_fresh_roar_after_retreat_and_reload() {
        let world = World::new();
        let mut g = party(23, Instinct::Restraint);
        g.player.pos = crate::world::CAMP_SUMMIT;
        g.player.stamina = 100.;
        g.player.hunger = 0.1;
        g.pride.stores = 0;
        g.update(
            0.05,
            crate::game::Control {
                roar: true,
                ..Default::default()
            },
            &world,
        );
        assert_eq!(g.campaign.steps & 1, 1);
        for _ in 0..20 {
            g.update(0.05, crate::game::Control::default(), &world);
            if g.retreat.is_some() {
                break;
            }
        }
        assert!(g.retreat.is_some());
        assert_eq!(g.campaign.steps & 1, 0);
        let save = crate::save::SaveData {
            game: Some(g),
            ..Default::default()
        };
        let mut g = crate::save::SaveData::decode(&serde_json::to_vec(&save).unwrap())
            .unwrap()
            .game
            .unwrap();
        g.complete_retreat(&world);
        g.player.pos = crate::world::CAMP_SUMMIT;
        for _ in 0..30 {
            g.update(0.05, crate::game::Control::default(), &world);
        }
        assert_eq!(g.chapter, 23);
        assert_eq!(g.progress(), (1, 2));
        g.update(
            0.05,
            crate::game::Control {
                roar: true,
                ..Default::default()
            },
            &world,
        );
        for _ in 0..30 {
            g.update(0.05, crate::game::Control::default(), &world);
        }
        assert_eq!(g.chapter, 24);
    }

    #[test]
    fn existing_return_save_starts_with_four_greetings_and_rejects_invalid_speaker() {
        let g = party(22, Instinct::Restraint);
        let data = crate::save::SaveData {
            game: Some(g),
            ..Default::default()
        };
        let mut json = serde_json::to_value(data).unwrap();
        let campaign = json["game"]["campaign"].as_object_mut().unwrap();
        for key in ["return_talks", "return_speaker", "return_talk_clock"] {
            campaign.remove(key);
        }
        let restored = crate::save::SaveData::decode(&serde_json::to_vec(&json).unwrap())
            .unwrap()
            .game
            .unwrap();
        assert_eq!(restored.chapter, 22);
        assert_eq!(restored.campaign.return_talks, 0);
        assert!(restored.pending_return_hunter().is_some());
        json["game"]["campaign"]["return_talks"] = serde_json::json!(13);
        let restored = crate::save::SaveData::decode(&serde_json::to_vec(&json).unwrap())
            .unwrap()
            .game
            .unwrap();
        assert_eq!(restored.campaign.return_talks, 12);
        assert_eq!(restored.pending_return_hunter(), Some(1));
        json["game"]["campaign"]["return_speaker"] = serde_json::json!(4);
        assert!(crate::save::SaveData::decode(&serde_json::to_vec(&json).unwrap()).is_err());
    }

    #[test]
    fn final_battle_branch_controls_real_damage_independently_of_duty() {
        let world = World::with_solids(vec![]);
        for instinct in [Instinct::Restraint, Instinct::Threat] {
            let mut g = party(21, instinct);
            g.player.pos = BOSS + V2::new(0., 2.);
            g.pride.pos = BOSS + V2::new(2., 0.);
            g.pride.command = Duty::Guard;
            for c in &mut g.pride.companions {
                c.pos = BOSS + V2::new(-2., 0.);
            }
            g.pride.home_duties = [Duty::Idle, Duty::Guard, Duty::Forage];
            let mut boss = Animal::new(40, Species::Rival, BOSS, 0.);
            boss.alert = 1.;
            boss.health = 320.;
            g.animals.push(boss);
            for _ in 0..20 {
                g.update_pride(0.05, &world);
            }
            if instinct == Instinct::Threat {
                assert_eq!(g.animals[0].health, 320.);
                assert!((0..4).all(|i| !g.mission_hunt(i)));
                assert!(!g.field_actors().iter().any(|a| matches!(
                    a.role,
                    crate::narrative::FieldRole::Sena
                        | crate::narrative::FieldRole::Nara
                        | crate::narrative::FieldRole::Imani
                        | crate::narrative::FieldRole::Kora
                )));
                g.chapter = 20;
                assert!(g.ridge_party_waiting().is_none());
            } else {
                assert!(g.animals[0].health < 320.);
                assert!((0..4).all(|i| g.mission_hunt(i)));
                assert!(g.pride.cooldown > 0.);
                assert!(g.pride.companions.iter().all(|c| c.cooldown > 0.));
            }
        }
    }
}
