use crate::{
    content::*,
    continuity::Departure,
    food::{FoodIn, FoodOut},
    game::{Animal, Game},
    math::V2,
    world::{Navigation, World},
};

pub(crate) const EMPTY_HUNT_SITES: [V2; 3] = [V2::new(-38., 20.), V2::new(57., 31.), STONES[2]];
pub(crate) const THORN_REINFORCEMENTS: [u32; 3] = [170, 171, 172];
pub const FINAL_GAZELLE: u32 = 950;
pub(crate) const FINAL_ESCAPE_SPEED: f32 = 16.;
pub const FINAL_KILL_DURATION: f32 = 4.6;

impl Game {
    pub const FINAL_KILL_DURATION: f32 = FINAL_KILL_DURATION;
    #[cfg(test)]
    pub(crate) fn finish_final_chase_for_test(&mut self, world: &World) {
        for _ in 0..2400 {
            self.move_final_actors(0.05, world);
            if let Some(a) = self.animals.iter().find(|a| a.id == FINAL_GAZELLE) {
                self.player.pos = (0..16)
                    .map(|i| {
                        world.resolve_body(
                            a.pos + V2::from_angle(i as f32 * 0.4) * 6.,
                            0.,
                            crate::world::Body::LION,
                        )
                    })
                    .find(|p| world.melee_clear(*p, a.pos))
                    .unwrap();
            }
            self.track_final_hunt(0.05, world);
            if self.campaign.final_chase == 3 {
                return;
            }
        }
        panic!(
            "chase stalled: phase={}, prey={:?}, king={:?}",
            self.campaign.final_chase,
            self.animals.iter().find(|a| a.id == FINAL_GAZELLE),
            self.animals.iter().find(|a| a.id == 40)
        );
    }
    pub fn final_kill_scene(&self) -> bool {
        self.chapter == 20 && self.final_hunt_active() && self.campaign.final_chase == 2
    }

    pub fn final_chase_target(&self) -> V2 {
        self.final_gazelle().map_or(EMPTY_HUNT_SITES[2], |a| a.pos)
    }

    pub fn final_gazelle(&self) -> Option<&Animal> {
        self.animals.iter().find(|a| a.id == FINAL_GAZELLE)
    }

    pub(crate) fn final_actor_protected(&self, id: u32) -> bool {
        id == FINAL_GAZELLE || id == 40 && self.chapter == 20 && self.final_hunt_active()
    }

    pub(crate) fn move_final_actors(&mut self, dt: f32, world: &World) {
        if self.chapter != 20 || !self.final_hunt_active() {
            return;
        }
        world.begin_navigation_frame();
        if self.campaign.searches == 2 && self.campaign.final_chase == 0 {
            self.summon_animal(
                FINAL_GAZELLE,
                crate::game::Species::Gazelle,
                EMPTY_HUNT_SITES[2] + V2::new(8., 0.),
                0.,
            );
        }
        if self.campaign.final_chase == 0 && self.campaign.searches == 3 {
            // A saved search that already reached the ridge resumes the chase.
            self.campaign.final_chase = 1;
            self.summon_animal(
                FINAL_GAZELLE,
                crate::game::Species::Gazelle,
                EMPTY_HUNT_SITES[2] + V2::new(8., 0.),
                0.,
            );
        }
        // The open center gives the killing blow and its camera room on both routes.
        let clue = BOSS;
        let stop = world.resolve_body(
            clue + (EMPTY_HUNT_SITES[2] - clue).unit() * 7.,
            0.,
            crate::game::Species::Gazelle.body(),
        );
        if matches!(self.campaign.final_chase, 1 | 2) {
            if !self.animals.iter().any(|a| a.id == 40) {
                self.summon_animal(40, crate::game::Species::Rival, clue, 3.);
            }
        }
        let prey = self.final_chase_target();
        let phase = self.campaign.final_chase;
        let access = self.access();
        for a in &mut self.animals {
            let destination = if a.id == FINAL_GAZELLE && a.alive() {
                if phase == 0 { a.home } else { stop }
            } else if a.id == 40 && phase < 3 {
                if phase == 2 { prey } else { clue }
            } else {
                continue;
            };
            a.stop_drinking();
            a.departure = None;
            a.final_departure = false;
            a.charge = 0.;
            a.windup = 0.;
            let speed = if a.id == FINAL_GAZELLE && phase == 1 {
                FINAL_ESCAPE_SPEED
            } else if phase == 2 {
                9.
            } else {
                6.
            };
            let before = a.pos;
            if a.pos.dist(destination) > if a.id == 40 && phase == 2 { 2. } else { 0.6 } {
                let species = a.species;
                (a.pos, a.yaw) = world.navigate(
                    access,
                    &mut a.navigation,
                    a.pos,
                    a.yaw,
                    destination,
                    dt * speed,
                    a.species.body(),
                    dt,
                    |p| species.camp_step(before, p),
                );
            }
            a.speed = a.pos.dist(before) / dt;
            a.species.stride_phase(&mut a.phase, a.speed, dt);
            a.arrival = (a.pos.dist(destination) > 0.6).then_some(destination);
        }
        if phase == 2 {
            let contact = self
                .animals
                .iter()
                .any(|a| a.id == 40 && a.pos.dist(prey) < 2.4);
            if contact {
                self.campaign.final_kill_clock =
                    (self.campaign.final_kill_clock + dt).min(FINAL_KILL_DURATION);
                let clock = self.campaign.final_kill_clock;
                for a in &mut self.animals {
                    if a.id == 40 {
                        let toward = if clock < 2.2 { prey } else { self.player.pos };
                        a.yaw = crate::math::angle_lerp(a.yaw, (toward - a.pos).angle(), dt * 5.);
                        a.strike_path = (0.95..1.65).contains(&clock).then_some((a.pos, prey));
                        a.cooldown = if a.strike_path.is_some() { 0.7 } else { 0. };
                        a.speed = 0.;
                    }
                    if a.id == FINAL_GAZELLE && clock >= 1.25 {
                        a.health = 0.;
                        a.food = 0;
                        a.corpse = 12.;
                        a.speed = 0.;
                        a.arrival = None;
                    }
                }
                if clock >= 1.25 && clock - dt < 1.25 {
                    self.emit(crate::game::Event::Hit, prey);
                }
                if clock >= 2.5 && clock - dt < 2.5 {
                    self.emit(crate::game::Event::Roar, prey);
                }
                if clock >= FINAL_KILL_DURATION {
                    self.campaign.final_chase = 3;
                    if let Some(king) = self.animals.iter_mut().find(|a| a.id == 40) {
                        king.arrival = None;
                        king.home = king.pos;
                        king.cooldown = 1.;
                        king.strike_path = None;
                    }
                    self.target = None;
                    self.mark_mainline(1);
                    self.notice(Text("Defeat the Ridge King.", "战胜赤岩之王。"));
                }
                self.save_due = true;
            }
        }
    }

    pub fn final_hunt_active(&self) -> bool {
        self.campaign.food_stolen && (19..CHAPTERS.len()).contains(&self.chapter)
    }

    pub(crate) fn steal_final_food(&mut self) {
        if self.campaign.food_stolen {
            return;
        }
        self.campaign.stolen_food = self.spend_food(FoodOut::Loss, self.pride.stores);
        self.campaign.raid_loss = self.campaign.stolen_food;
        self.campaign.absent_prey = self
            .animals
            .iter()
            .filter(|a| !a.species.predator())
            .cloned()
            .collect();
        for a in std::mem::take(&mut self.campaign.seasonal_prey) {
            if !self
                .campaign
                .absent_prey
                .iter()
                .any(|saved| saved.id == a.id)
            {
                self.campaign.absent_prey.push(a);
            }
        }
        self.campaign.food_stolen = true;
        self.campaign.searches = 0;
        self.campaign.search_clock = 0.;
        self.campaign.final_chase = 0;
        self.campaign.final_kill_clock = 0.;
        if self.chapter == 20 {
            self.campaign.steps &= !1;
        }
        self.notice(Text(
            "Not one scrap remains. Find the next meal in Sungrass.",
            "连一口残肉也没留下。去日辉草原，尽快找回下一餐。",
        ));
        self.save_due = true;
    }

    pub(crate) fn normalize_final_hunt(&mut self) {
        if !self.campaign.food_stolen
            && (self.chapter == 19 && self.campaign.raid_done || (20..24).contains(&self.chapter))
        {
            self.steal_final_food();
        }
        if self.chapter == CHAPTERS.len() {
            self.restore_final_food();
        }
    }

    pub(crate) fn track_final_hunt(&mut self, dt: f32, world: &World) {
        if !self.final_hunt_active() || self.chapter != 20 {
            return;
        }
        let search = self.campaign.searches as usize;
        if search >= 2 {
            let prey = self.final_chase_target();
            if self.campaign.final_chase == 0
                && self
                    .animals
                    .iter()
                    .any(|a| a.id == FINAL_GAZELLE && a.arrival.is_none())
                && self.player.pos.dist(prey) < 14.
            {
                self.campaign.searches = 3;
                self.campaign.final_chase = 1;
                self.notice(Text(
                    "The gazelle flees along the rocks. Follow it.",
                    "瞪羚沿岩石间的兽道逃走。跟上它。",
                ));
                self.save_due = true;
            } else if self.campaign.final_chase == 1
                && self
                    .animals
                    .iter()
                    .any(|a| a.id == FINAL_GAZELLE && a.arrival.is_none())
                && self
                    .animals
                    .iter()
                    .any(|a| a.id == 40 && a.arrival.is_none())
                && self.player.pos.dist(prey) < 20.
                && world.melee_clear(self.player.pos, prey)
            {
                self.campaign.final_chase = 2;
                self.player.attack = 0.;
                self.player.bite_origin = None;
                self.player.speed = 0.;
                self.player.clear_movement_action();
                self.target = None;
                self.save_due = true;
            }
            return;
        }
        if let Some(&site) = EMPTY_HUNT_SITES.get(search) {
            let empty = !self
                .animals
                .iter()
                .any(|a| !a.species.predator() && a.active() && a.pos.dist(site) < 20.);
            if self.player.pos.dist(site) < 6. && empty {
                self.campaign.search_clock = (self.campaign.search_clock + dt).min(3.);
                if self.campaign.search_clock >= 3. {
                    self.campaign.searches += 1;
                    self.campaign.search_clock = 0.;
                    self.notice(if search == 0 {
                        Text(
                            "No prey, only tracks leading away. Try the eastern territory.",
                            "蹄印全都朝外，这里找不到食物。去东岸领地。",
                        )
                    } else {
                        Text(
                            "Both territories are empty. The spring is your last hope for food.",
                            "两片领地都空了。去泉边，那里是这一餐最后的希望。",
                        )
                    });
                    self.save_due = true;
                }
            } else {
                self.campaign.search_clock = 0.;
            }
        }
    }

    pub(crate) fn sync_final_prey(&mut self, world: &World) {
        if !self.campaign.food_stolen {
            return;
        }
        let player = self.player.pos;
        let visible = crate::continuity::VISIBLE_WILDLIFE_RADIUS;
        if self.final_hunt_active() {
            // Keep nearby animals moving continuously; archive only beyond
            // every draw radius, including camera lag and body extents.
            for a in &mut self.animals {
                if a.species.predator() || a.id == FINAL_GAZELLE {
                    continue;
                }
                if a.alive() && !a.final_departure {
                    a.depart(world, player, Departure::Migrate);
                }
            }
            self.animals.retain(|a| {
                a.species.predator() || a.id == FINAL_GAZELLE || a.pos.dist(player) <= visible
            });
            return;
        }
        let pending = std::mem::take(&mut self.campaign.absent_prey);
        for saved in pending {
            if let Some(i) = self.animals.iter().position(|a| a.id == saved.id) {
                if self.animals[i].alive() {
                    let a = &mut self.animals[i];
                    a.departure = None;
                    a.final_departure = false;
                    a.arrival = Some(saved.home);
                    a.home = saved.home;
                    a.navigation = Navigation::default();
                    continue;
                }
                if self.animals[i].pos.dist(player) <= visible {
                    self.campaign.absent_prey.push(saved);
                    continue;
                }
                self.animals.remove(i);
            }
            let start =
                crate::continuity::animal_entry(world, player, saved.pos, saved.yaw, saved.species);
            if start.dist(player) <= visible {
                self.campaign.absent_prey.push(saved);
                continue;
            }
            let mut returning: Animal = saved;
            returning.pos = start;
            returning.departure = None;
            returning.final_departure = false;
            returning.arrival = returning.alive().then_some(returning.home);
            returning.story_fleeing = false;
            returning.story_returning = false;
            returning.navigation = Navigation::default();
            self.animals.push(returning);
            self.save_due = true;
        }
    }

    pub(crate) fn restore_final_food(&mut self) {
        if self.campaign.food_stolen {
            let food = std::mem::take(&mut self.campaign.stolen_food);
            self.add_food(FoodIn::Gift, food);
        }
    }

    pub fn thorn_final_battle(&self) -> bool {
        self.campaign.pact == crate::campaign::WaterPact::Separate
            && !self.boss_dead
            && self.chapter == 21
    }

    pub(crate) fn sync_thorn_reinforcements(&mut self) {
        let world = (self.thorn_final_battle()
            && THORN_REINFORCEMENTS.iter().enumerate().any(|(i, id)| {
                self.campaign.thorn_defeated & (1 << i) == 0
                    && !self.animals.iter().any(|a| a.id == *id)
            }))
        .then(World::new);
        let center = self
            .animals
            .iter()
            .find(|a| a.id == 40 && a.alive() && a.arrival.is_none())
            .map_or(self.boss_clue(), |a| a.pos);
        for (i, id) in THORN_REINFORCEMENTS.into_iter().enumerate() {
            if !self.thorn_final_battle() {
                self.disperse_thorn_lioness(id, i);
                continue;
            }
            if self
                .animals
                .iter()
                .any(|a| a.id == id && (!a.alive() || a.final_departure))
            {
                self.campaign.thorn_defeated |= 1 << i;
            }
            if self.campaign.thorn_defeated & (1 << i) == 0
                && !self.animals.iter().any(|a| a.id == id)
            {
                let world = world.as_ref().unwrap();
                let species = crate::game::Species::Nomad;
                let position = (0..24).find_map(|step| {
                    let angle = i as f32 * 2.1 + step as f32 * std::f32::consts::TAU / 24.;
                    let p = center + V2::from_angle(angle) * 7.;
                    let yaw = (self.player.pos - p).angle();
                    (world.body_clear(p, yaw, species.body())
                        && p.dist(self.player.pos) > 3.5
                        && self
                            .animals
                            .iter()
                            .all(|a| !a.alive() || p.dist(a.pos) > 3.5))
                    .then_some((p, yaw))
                });
                if let Some((pos, yaw)) = position {
                    self.animals.push(Animal::new(id, species, pos, yaw));
                    self.save_due = true;
                }
            }
        }
    }

    fn disperse_thorn_lioness(&mut self, id: u32, member: usize) {
        let Some(a) = self.animals.iter_mut().find(|a| a.id == id) else {
            return;
        };
        if !a.alive() || a.final_departure {
            return;
        }
        let exits = [V2::new(-68., -10.), V2::new(60., -80.), V2::new(12., 55.)];
        a.depart(
            &World::new(),
            self.player.pos,
            Departure::Disperse(exits[member]),
        );
        self.save_due = true;
    }

    /// Scarcity is a chapter state. The elephant hunt temporarily clears
    /// ordinary prey; subsequent chapters restore only the retained slots.
    pub(crate) fn sync_seasonal_prey(&mut self, world: &World) {
        if self.final_hunt_active() {
            return;
        }
        let scarce =
            self.chapter == 10 && self.campaign.steps & 2 != 0 || (11..24).contains(&self.chapter);
        let temporary = self.chapter == 11;
        let player = self.player.pos;
        let visible = crate::continuity::VISIBLE_WILDLIFE_RADIUS;
        let absent = |id: u32| temporary && id < 100 || scarce && Self::reduced_prey_slot(id);
        for a in &mut self.animals {
            if !a.species.predator() && absent(a.id) {
                if !self
                    .campaign
                    .seasonal_prey
                    .iter()
                    .any(|saved| saved.id == a.id)
                {
                    self.campaign.seasonal_prey.push(a.clone());
                    self.save_due = true;
                }
                if a.alive() && !a.final_departure {
                    a.depart(world, player, Departure::Migrate);
                }
            }
        }
        self.animals
            .retain(|a| a.species.predator() || !absent(a.id) || a.pos.dist(player) <= visible);
        let saved = std::mem::take(&mut self.campaign.seasonal_prey);
        for mut a in saved {
            if absent(a.id) {
                self.campaign.seasonal_prey.push(a);
                continue;
            }
            if let Some(existing) = self.animals.iter_mut().find(|current| current.id == a.id) {
                if existing.alive() {
                    existing.departure = None;
                    existing.final_departure = false;
                    existing.arrival = Some(a.home);
                    existing.home = a.home;
                    existing.navigation = Navigation::default();
                } else {
                    self.campaign.seasonal_prey.push(a);
                }
                continue;
            }
            let start = crate::continuity::animal_entry(world, player, a.home, a.yaw, a.species);
            if start.dist(player) <= visible {
                self.campaign.seasonal_prey.push(a);
                continue;
            }
            a.pos = start;
            a.departure = None;
            a.final_departure = false;
            a.arrival = a.alive().then_some(a.home);
            a.navigation = Navigation::default();
            self.animals.push(a);
            self.save_due = true;
        }
    }

    pub(crate) fn reduced_prey_slot(id: u32) -> bool {
        (6..40).contains(&id) && id % 2 == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        campaign::Instinct,
        game::{Control, Species},
        pride::Duty,
        save::SaveData,
    };

    fn load(g: Game) -> Game {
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
    }

    fn setup() -> Game {
        let mut g = Game::new(1);
        g.chapter = 20;
        g.story.chapter = 20;
        g.campaign.food_missions_done = 7;
        g.campaign.instinct = Instinct::Restraint;
        g.campaign.nara_joined = true;
        g.campaign.sisters_joined = true;
        g.pride.recruited = true;
        g.pride.cub = true;
        g.pride.stores = 24;
        g.territories = [true; 3];
        g
    }

    #[test]
    fn surviving_thorn_lionesses_disperse_continuously_through_victory_and_reload() {
        let world = World::new();
        let mut g = setup();
        g.chapter = 21;
        g.campaign.pact = crate::campaign::WaterPact::Separate;
        g.player.pos = BOSS;
        g.player.hunger = 100.;
        g.animals = THORN_REINFORCEMENTS
            .into_iter()
            .enumerate()
            .map(|(i, id)| {
                Animal::new(
                    id,
                    crate::game::Species::Nomad,
                    world.resolve_body(
                        BOSS + V2::new(3. + i as f32 * 3., 6.),
                        0.,
                        crate::world::Body::LION,
                    ),
                    0.,
                )
            })
            .collect();
        g.boss_dead = true;
        g.campaign.mainline_hold = crate::mainline::VICTORY_HOLD;
        let initial = g.animals.iter().map(|a| (a.id, a.pos)).collect::<Vec<_>>();
        g.update(0.05, Default::default(), &world);
        let exits = g
            .animals
            .iter()
            .map(|a| a.departure.unwrap())
            .collect::<Vec<_>>();
        assert!(exits[0].dist(exits[1]) > 20.);
        assert!(exits[1].dist(exits[2]) > 20.);
        assert!(initial.iter().all(|(id, p)| {
            let a = g.animals.iter().find(|a| a.id == *id).unwrap();
            a.pos.dist(*p) > 0.01 && a.pos.dist(*p) < 0.5
        }));
        g = load(g);
        for _ in 0..1800 {
            let before = g.animals.iter().map(|a| (a.id, a.pos)).collect::<Vec<_>>();
            g.update(0.05, Default::default(), &world);
            for (id, p) in before {
                if let Some(a) = g.animals.iter().find(|a| a.id == id) {
                    assert!(a.pos.dist(p) < 0.5, "visible relocation: {id}");
                } else {
                    assert!(p.dist(g.player.pos) > 65.5, "visible removal: {id}");
                }
            }
            if !g
                .animals
                .iter()
                .any(|a| THORN_REINFORCEMENTS.contains(&a.id))
            {
                return;
            }
        }
        panic!("retreat did not finish: {:?}", g.animals);
    }

    #[test]
    fn thorn_lionesses_start_beside_the_king_and_keep_their_positions_on_reload() {
        let world = World::new();
        let mut g = setup();
        g.chapter = 21;
        g.story.chapter = 21;
        g.campaign.pact = crate::campaign::WaterPact::Separate;
        g.player.pos = BOSS + V2::new(10., 10.);
        g.animals.clear();
        let king_pos = world.resolve_body(g.boss_clue(), 3., Species::Rival.body());
        g.animals
            .push(Animal::new(40, Species::Rival, king_pos, 3.));
        g.sync_thorn_reinforcements();
        let initial: Vec<_> = g
            .animals
            .iter()
            .filter(|a| THORN_REINFORCEMENTS.contains(&a.id))
            .map(|a| {
                assert!(a.pos.dist(king_pos) < 8.);
                assert!(a.arrival.is_none());
                assert!(world.body_clear(a.pos, a.yaw, a.species.body()));
                (a.id, a.pos)
            })
            .collect();
        assert_eq!(initial.len(), 3);
        let mut loaded = load(g);
        loaded.sync_thorn_reinforcements();
        for (id, pos) in initial {
            assert_eq!(loaded.animals.iter().find(|a| a.id == id).unwrap().pos, pos);
        }
        let guard = loaded.animals.iter().find(|a| a.id == 170).unwrap();
        loaded.player.pos = guard.pos + V2::new(1., 1.);
        loaded.update_animals(0.05, &world);
        assert!(
            loaded
                .animals
                .iter()
                .any(|a| THORN_REINFORCEMENTS.contains(&a.id) && a.windup > 0.),
            "nearby reinforcements must fight without an arrival phase"
        );
    }

    #[test]
    fn thorn_support_is_exclusive_to_separate_and_dead_support_never_respawns() {
        let world = World::new();
        for pact in [
            crate::campaign::WaterPact::Shared,
            crate::campaign::WaterPact::Separate,
        ] {
            let mut g = setup();
            g.campaign.pact = pact;
            g.campaign.searches = 1;
            g.sync_thorn_reinforcements();
            assert!(
                g.animals
                    .iter()
                    .all(|a| !THORN_REINFORCEMENTS.contains(&a.id))
            );
            g.campaign.searches = 3;
            g.chapter = 21;
            g.sync_thorn_reinforcements();
            let count = g
                .animals
                .iter()
                .filter(|a| THORN_REINFORCEMENTS.contains(&a.id))
                .count();
            assert_eq!(
                count,
                if pact == crate::campaign::WaterPact::Separate {
                    3
                } else {
                    0
                }
            );
            if count == 0 {
                continue;
            }
            assert!(
                g.animals
                    .iter()
                    .filter(|a| THORN_REINFORCEMENTS.contains(&a.id))
                    .all(|a| a.pos.dist(g.boss_clue()) < 8.
                        && a.arrival.is_none()
                        && world.body_clear(a.pos, a.yaw, a.species.body()))
            );
            g.chapter = 21;
            assert!(g.objective_hint().1.contains("荆棘"));
            let a = g.animals.iter_mut().find(|a| a.id == 170).unwrap();
            a.health = 0.;
            g.sync_thorn_reinforcements();
            g.animals.retain(|a| a.id != 170);
            let mut g = load(g);
            g.sync_thorn_reinforcements();
            assert!(!g.animals.iter().any(|a| a.id == 170));
            let a = g.animals.iter_mut().find(|a| a.id == 171).unwrap();
            a.flee_defeated(&world, g.player.pos);
            g.sync_thorn_reinforcements();
            g.animals.retain(|a| a.id != 171);
            g = load(g);
            g.sync_thorn_reinforcements();
            assert!(!g.animals.iter().any(|a| a.id == 171));
            g.boss_dead = true;
            let positions = g.animals.iter().map(|a| (a.id, a.pos)).collect::<Vec<_>>();
            g.sync_thorn_reinforcements();
            for (id, pos) in positions {
                assert_eq!(g.animals.iter().find(|a| a.id == id).unwrap().pos, pos);
            }
            assert!(
                g.animals
                    .iter()
                    .filter(|a| THORN_REINFORCEMENTS.contains(&a.id) && a.alive())
                    .all(|a| a.departure.is_some())
            );
            g.update_animals(0.05, &world);
        }
    }

    #[test]
    fn ecology_counts_stay_reduced_through_migration_reload_and_finale() {
        let world = World::new();
        let mut g = Game::new(1);
        let count = |g: &Game| {
            g.animals
                .iter()
                .filter(|a| a.id < 40 && !a.species.predator())
                .count()
        };
        let initial = count(&g);
        g.player.pos = V2::new(-65., -95.);
        g.chapter = 10;
        g.campaign.steps = 2;
        for _ in 0..5000 {
            g.update_animals(0.05, &world);
        }
        let reduced = count(&g);
        assert!(reduced > 0 && reduced < initial, "{initial} -> {reduced}");
        g.chapter = 11;
        for _ in 0..5000 {
            g.update_animals(0.05, &world);
        }
        assert_eq!(count(&g), 0);
        let mut g = load(g);
        for chapter in [12, 15, 18] {
            g.chapter = chapter;
            g.sync_seasonal_prey(&world);
            assert_eq!(count(&g), reduced);
            assert!(
                !g.animals
                    .iter()
                    .any(|a| !a.species.predator() && Game::reduced_prey_slot(a.id))
            );
            g = load(g);
        }
        g.chapter = 20;
        g.steal_final_food();
        for _ in 0..5000 {
            g.update_animals(0.05, &world);
        }
        assert_eq!(count(&g), 0);
        g.chapter = 24;
        g.sync_final_prey(&world);
        g.update_animals(0.05, &world);
        assert_eq!(count(&g), initial);
        assert_eq!(
            g.animals
                .iter()
                .filter(|a| (90..96).contains(&a.id))
                .count(),
            6
        );
        g = load(g);
        g.update_animals(0.05, &world);
        for a in &g.animals {
            assert_eq!(g.animals.iter().filter(|other| other.id == a.id).count(), 1);
        }
        println!(
            "Ecology: {initial} -> {reduced} -> 0 -> {reduced} -> 0 -> {} (+6 postgame slots)",
            initial + 6
        );
    }

    #[test]
    fn legacy_calendar_is_ignored_and_food_log_remains_cumulative() {
        let mut g = setup();
        g.chapter = 12;
        g.collect_food(2);
        let balance = g.food_today();
        let mut value = serde_json::to_value(&g).unwrap();
        value["time"] = serde_json::json!(719.9);
        value["day"] = serde_json::json!(99);
        value["campaign"]["supply_clock"] = serde_json::json!(719.9);
        value["campaign"]["dry_today"] = serde_json::json!(true);
        let mut g: Game = serde_json::from_value(value).unwrap();
        g.update_supplies(0.2);
        assert_eq!(g.food_today(), balance);
        let current = serde_json::to_value(&g).unwrap();
        assert!(current.get("day").is_none() && current.get("time").is_none());
        assert!(current["campaign"].get("supply_clock").is_none());
        assert!(current["campaign"].get("dry_today").is_none());
    }

    #[test]
    fn final_raid_always_steals_every_portion_once_and_preserves_the_ledger() {
        for stores in [0, 1, 20, 48] {
            for win in [false, true] {
                let mut g = setup();
                g.chapter = 19;
                g.story.chapter = 19;
                g.campaign.steps = 1;
                g.campaign.raid_started = true;
                g.campaign.raid_time = if win { 180. } else { 0. };
                g.pride.stores = stores;
                g.sync_food_log();
                g.animals = [150, 151]
                    .map(|id| {
                        let mut a = Animal::new(id, Species::Hyena, CAMP, 0.);
                        if win {
                            a.health = 0.;
                        }
                        a
                    })
                    .to_vec();
                g.track_story(0.05, &World::new());
                assert_eq!(g.pride.stores, 0);
                assert_eq!(g.campaign.stolen_food, stores);
                assert_eq!(g.food_today().lost, stores);
                assert_eq!(g.progress(), (1, 1));
                let mut g = load(g);
                g.steal_final_food();
                assert_eq!(g.campaign.stolen_food, stores);
                assert_eq!(g.food_today().lost, stores);
                println!("Final raid: {stores} -> 0, won={win}, one loss entry");
            }
        }
    }

    #[test]
    fn empty_searches_are_ordered_saved_and_the_last_gazelle_unlocks_the_king() {
        let world = World::new();
        let mut g = setup();
        g.steal_final_food();
        g.player.pos = EMPTY_HUNT_SITES[1];
        g.track_final_hunt(3., &world);
        assert_eq!(g.campaign.searches, 0);
        g.player.pos = EMPTY_HUNT_SITES[0];
        g.animals = vec![Animal::new(0, Species::Gazelle, g.player.pos, 0.)];
        g.track_final_hunt(3., &world);
        assert_eq!(g.campaign.searches, 0);
        g.animals.clear();
        g.track_final_hunt(1.5, &world);
        let mut g = load(g);
        g.track_final_hunt(1.5, &world);
        assert_eq!(g.campaign.searches, 1);
        assert!(g.objective_hint().1.contains("东岸"));
        g.player.pos = EMPTY_HUNT_SITES[1];
        g.track_final_hunt(3., &world);
        assert_eq!(g.campaign.searches, 2);
        assert!(g.objective_hint().1.contains("泉边"));
        g.player.pos = EMPTY_HUNT_SITES[2];
        g.track_final_hunt(3., &world);
        assert_eq!(g.campaign.searches, 2);
        g.player.pos = EMPTY_HUNT_SITES[1];
        g.finish_final_chase_for_test(&world);
        assert_eq!(g.campaign.searches, 3);
        assert_eq!(g.progress(), (1, 1));
    }
    #[test]
    fn separate_route_king_reaches_a_body_clear_cinematic_position() {
        let world = World::new();
        let mut g = setup();
        g.campaign.pact = crate::campaign::WaterPact::Separate;
        g.campaign.instinct = Instinct::Threat;
        g.steal_final_food();
        g.campaign.searches = 3;
        g.campaign.final_chase = 1;
        g.player.pos = EMPTY_HUNT_SITES[2];
        g.animals.clear();
        g.summon_animal(FINAL_GAZELLE, Species::Gazelle, EMPTY_HUNT_SITES[2], 0.);
        g.summon_animal(40, Species::Rival, g.boss_clue(), 3.);
        for _ in 0..1200 {
            g.move_final_actors(0.05, &world);
            if g.animals.iter().any(|a| a.id == 40 && a.arrival.is_none()) {
                let king = g.animals.iter().find(|a| a.id == 40).unwrap();
                assert!(world.body_clear(king.pos, king.yaw, king.species.body()));
                assert!(king.pos.dist(BOSS) < 0.6);
                return;
            }
        }
        panic!(
            "king cannot finish the arrival: {:?}",
            g.animals.iter().find(|a| a.id == 40)
        );
    }

    #[test]
    fn chase_is_continuous_invulnerable_and_kill_scene_resumes_without_rewards() {
        let world = World::new();
        for pact in [
            crate::campaign::WaterPact::Shared,
            crate::campaign::WaterPact::Separate,
        ] {
            for instinct in [Instinct::Restraint, Instinct::Threat] {
                let mut g = setup();
                g.campaign.pact = pact;
                g.campaign.instinct = instinct;
                g.steal_final_food();
                g.animals.retain(|a| a.species.predator());
                g.campaign.searches = 2;
                g.player.pos = EMPTY_HUNT_SITES[1];
                g.move_final_actors(0.05, &world);
                let a = g.animals.iter().find(|a| a.id == FINAL_GAZELLE).unwrap();
                assert!(a.pos.dist(g.player.pos) > 55.);
                let mut reloaded_chase = false;
                let mut reloaded_kill = false;
                let mut reloaded_threat = false;
                let mut fastest = 0_f32;
                for _ in 0..2400 {
                    let before = g.final_chase_target();
                    g.move_final_actors(0.05, &world);
                    let after = g.final_chase_target();
                    assert!(before.dist(after) <= FINAL_ESCAPE_SPEED * 0.05 + 0.01);
                    if g.campaign.final_chase == 1 {
                        fastest = fastest.max(before.dist(after) / 0.05);
                    }
                    let index = g
                        .animals
                        .iter()
                        .position(|a| a.id == FINAL_GAZELLE)
                        .unwrap();
                    if g.animals[index].alive() {
                        let hp = g.animals[index].health;
                        g.hurt_animal(index, 1000.);
                        g.hurt_animal_from(index, 1000., after, true);
                        assert_eq!(g.animals[index].health, hp);
                    }
                    g.player.pos = (0..16)
                        .map(|i| {
                            world.resolve_body(
                                after + V2::from_angle(i as f32 * 0.4) * 6.,
                                0.,
                                crate::world::Body::LION,
                            )
                        })
                        .find(|p| world.melee_clear(*p, after))
                        .unwrap();
                    g.track_final_hunt(0.05, &world);
                    if !reloaded_chase && g.campaign.final_chase == 1 {
                        g = load(g);
                        reloaded_chase = true;
                    }
                    if !reloaded_kill && g.campaign.final_kill_clock >= 0.5 {
                        let pos = g.player.pos;
                        let hunger = g.player.hunger;
                        let mut resumed = load(g);
                        resumed.update(
                            0.05,
                            crate::game::Control {
                                movement: V2::new(1., 0.),
                                attack: true,
                                jump: true,
                                interact: true,
                                ..Default::default()
                            },
                            &world,
                        );
                        assert_eq!(resumed.player.pos, pos);
                        assert_eq!(resumed.player.hunger, hunger);
                        g = resumed;
                        reloaded_kill = true;
                    }
                    if !reloaded_threat && g.campaign.final_kill_clock >= 2.8 {
                        let clock = g.campaign.final_kill_clock;
                        g = load(g);
                        assert_eq!(g.campaign.final_kill_clock, clock);
                        assert!(g.final_kill_scene());
                        assert_eq!(g.final_gazelle().unwrap().health, 0.);
                        reloaded_threat = true;
                    }
                    if g.campaign.final_chase == 3 {
                        break;
                    }
                }
                assert!(
                    reloaded_chase && reloaded_kill && reloaded_threat,
                    "pact={pact:?}, instinct={instinct:?}, phase={}, clock={}, prey={:?}, king={:?}",
                    g.campaign.final_chase,
                    g.campaign.final_kill_clock,
                    g.animals.iter().find(|a| a.id == FINAL_GAZELLE),
                    g.animals.iter().find(|a| a.id == 40)
                );
                assert!(fastest > 7.8 * 1.9, "escape speed {fastest}");
                assert_eq!(g.campaign.final_chase, 3);
                assert!(
                    g.animals
                        .iter()
                        .any(|a| a.id == FINAL_GAZELLE && !a.alive() && a.food == 0)
                );
                assert_eq!(g.pride.stores, 0);
                let mut g = load(g);
                g.update(0.05, crate::game::Control::default(), &world);
                assert_eq!(g.chapter, 21);
                let king = g.animals.iter().position(|a| a.id == 40).unwrap();
                let hp = g.animals[king].health;
                g.animals[king].arrival = None;
                g.hurt_animal(king, 10.);
                assert!(g.animals[king].health < hp);
            }
        }
    }

    #[test]
    fn real_terrain_exodus_keeps_visible_positions_continuous_and_returns_prey_after_ending() {
        let world = World::new();
        let mut g = setup();
        g.player.pos = EMPTY_HUNT_SITES[0];
        let home = world.resolve_body(g.player.pos + V2::new(3., 0.), 0., Species::Gazelle.body());
        g.animals = vec![Animal::new(0, Species::Gazelle, home, 0.)];
        g.steal_final_food();
        let mut departed = false;
        for frame in 0..3000 {
            let before = g.animals.iter().find(|a| a.id == 0).map(|a| a.pos);
            g.update_animals(0.05, &world);
            if let Some(a) = g.animals.iter().find(|a| a.id == 0) {
                assert!(
                    a.pos.dist(before.unwrap()) <= Species::Gazelle.speed() * 0.05 + 0.011,
                    "visible jump at frame {frame}: {:?}",
                    a.pos
                );
            } else {
                assert!(before.unwrap().dist(g.player.pos) > 66.);
                departed = true;
                break;
            }
            if frame == 120 {
                g = load(g);
            }
        }
        assert!(departed, "prey must actually leave: {:?}", g.animals);
        assert_eq!(g.collect_food(3), 0);
        g = load(g);
        assert_eq!(g.campaign.absent_prey.len(), 1);
        g.chapter = 24;
        g.restore_final_food();
        assert_eq!(g.pride.stores, 24);
        g.restore_final_food();
        assert_eq!(g.pride.stores, 24);
        g.sync_final_prey(&world);
        let returned = g.animals.iter().find(|a| a.id == 0).unwrap();
        assert!(returned.pos.dist(g.player.pos) > 66.);
        assert!(returned.alive());
        assert!(returned.home.dist(home) < 0.1);
        assert!(g.campaign.absent_prey.is_empty());
        g.update_animals(0.05, &world);
        assert!(g.animals.iter().any(|a| (90..96).contains(&a.id)));
        assert_eq!(g.food_today().gifts, 24);
    }

    #[test]
    fn missing_prey_do_not_respawn_and_visible_carcasses_are_not_removed() {
        let world = World::new();
        let mut g = setup();
        g.player.pos = V2::new(-40., 20.);
        let mut a = Animal::new(0, Species::Gazelle, g.player.pos, 0.);
        a.health = 0.;
        a.corpse = 10.;
        a.food = 3;
        g.animals = vec![a];
        g.steal_final_food();
        g.update_animals(0.05, &world);
        assert_eq!(g.animals[0].corpse, 9.95);
        for _ in 0..300 {
            g.update_animals(0.05, &world);
        }
        assert!(!g.animals[0].alive());
        assert!(!g.animals.iter().any(|a| matches!(a.id, 96 | 97)));
    }

    #[test]
    fn every_ordinary_prey_leaves_even_with_an_existing_departure_route() {
        let world = World::new();
        let mut g = setup();
        for a in &mut g.animals {
            a.pos = world.resolve_body(a.pos, a.yaw, a.species.body());
            if !a.species.predator() {
                a.begin_departure(a.pos + V2::new(1., 0.));
            }
        }
        g.steal_final_food();
        let ids = g
            .campaign
            .absent_prey
            .iter()
            .map(|a| a.id)
            .collect::<Vec<_>>();
        for _ in 0..5000 {
            g.update_animals(0.05, &world);
            if g.animals.iter().all(|a| a.species.predator()) {
                break;
            }
        }
        assert!(
            g.animals.iter().all(|a| a.species.predator()),
            "{:?}",
            g.animals
                .iter()
                .filter(|a| !a.species.predator())
                .collect::<Vec<_>>()
        );
        let mut g = load(g);
        g.chapter = 24;
        g.restore_final_food();
        g.sync_final_prey(&world);
        for id in ids {
            assert_eq!(g.animals.iter().filter(|a| a.id == id).count(), 1);
        }
        assert!(g.campaign.absent_prey.is_empty());
    }

    #[test]
    fn cub_branch_controls_all_four_lionesses_and_work_resumes_after_the_roar() {
        let world = World::new();
        for alive in [false, true] {
            let mut g = setup();
            g.campaign.instinct = if alive {
                Instinct::Restraint
            } else {
                Instinct::Threat
            };
            g.pride.cub = alive;
            g.pride.command = Duty::Forage;
            g.pride.home_duties = [Duty::Forage, Duty::Guard, Duty::Idle];
            let duties = (0..4).map(|i| g.duty(i)).collect::<Vec<_>>();
            g.animals.clear();
            g.steal_final_food();
            g.player.pos = V2::new(-38., 20.);
            for i in 0..4 {
                assert_eq!(g.active_duty(i), Duty::Idle);
                assert!(!g.assign_duty(i, Duty::Hunt));
            }
            for _ in 0..1000 {
                world.begin_navigation_frame();
                g.update_pride(0.05, &world);
            }
            for i in 0..4 {
                let p = g.hunter_position(i);
                assert!(
                    if alive {
                        p.dist(g.player.pos) < 10.
                    } else {
                        p.dist(CAMP) < 14.
                    },
                    "alive={alive} member={i} at {p:?}"
                );
            }
            g.chapter = 23;
            g.story.chapter = 23;
            g.player.pos = crate::world::CAMP_SUMMIT;
            g.campaign.flagged = true;
            g.campaign.steps = 0;
            g.player.hunger = 100.;
            g.player.stamina = 100.;
            g.update(0.05, Control::default(), &world);
            assert_eq!(g.chapter, 23);
            g.update(
                0.05,
                Control {
                    roar: true,
                    ..Default::default()
                },
                &world,
            );
            for _ in 0..100 {
                g.update(0.05, Control::default(), &world);
            }
            assert_eq!(g.chapter, 24);
            assert_eq!(g.pride.stores, 24);
            assert_eq!((0..4).map(|i| g.duty(i)).collect::<Vec<_>>(), duties);
            assert!(g.assign_duty(3, Duty::Hunt));
        }
    }
}
