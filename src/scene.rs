use crate::{
    animals::{self, JumpPose, Pose},
    geometry::*,
};
use raylib_sys as r;
use savanna_pride::{
    campaign::{Access, CUB_RESCUE_CHAPTER, HERD_ID},
    content::*,
    game::{ChargeLane, Companion, Event, Game, MeleeStrike, Species},
    math::*,
    narrative::FieldRole,
    save::VIEW_PITCH,
    wild::{DenState, EncounterKind, RIVAL_DENS},
    world::*,
};
use std::{
    f32::consts::{PI, TAU},
    ffi::CString,
};

pub struct Camera {
    pub yaw: f32,
    pub pitch: f32,
    pub focus: V2,
    pub y: f32,
    pub distance: f32,
    pub story_distance: Option<f32>,
    kill_view: Option<(f32, f32)>,
    kill_return: Option<(f32, f32)>,
    clearance: f32,
    lift: f32,
    recenter: Option<f32>,
}
impl Camera {
    pub const OPENING_DURATION: f32 = 4.5;
    pub const OPENING_DISTANCE: f32 = 13.5;
    pub const OPENING_PITCH: f32 = 0.30;

    pub fn opening(&mut self, lion: V2, heading: f32, elapsed: f32) {
        let t = (elapsed / Self::OPENING_DURATION).clamp(0., 1.);
        let eased = t * t * t * (t * (t * 6. - 15.) + 10.);
        self.yaw = heading - 0.55 * (1. - eased);
        self.pitch = Self::OPENING_PITCH + 0.18 * (1. - eased);
        self.distance = Self::OPENING_DISTANCE + 11.5 * (1. - eased);
        self.focus = lion + V2::from_angle(heading) * (10. * (1. - eased));
        self.y = height(self.focus) + 1.1;
        self.recenter = None;
        if elapsed == 0. {
            self.clearance = self.distance;
            self.lift = 0.;
        }
    }

    pub fn new(p: V2) -> Self {
        Self {
            yaw: 0.,
            pitch: 0.36,
            focus: p,
            y: height(p) + 1.1,
            distance: 10.5,
            story_distance: None,
            kill_view: None,
            kill_return: None,
            clearance: 10.5,
            lift: 0.,
            recenter: None,
        }
    }
    pub fn update(&mut self, p: V2, turn: f32, vertical: f32, dt: f32) {
        self.update_at_height(p, height(p), turn, vertical, dt);
    }
    pub fn update_at_height(&mut self, p: V2, feet_y: f32, turn: f32, vertical: f32, dt: f32) {
        if turn.abs() > 0.05 {
            self.recenter = None;
        } else if let Some(yaw) = self.recenter {
            self.yaw = angle_lerp(self.yaw, yaw, dt * 9.);
            self.pitch += (0.36 - self.pitch) * (dt * 7.).min(1.);
            if (angle_lerp(self.yaw, yaw, 1.) - self.yaw).abs() < 0.005 {
                self.recenter = None;
            }
        }
        self.yaw -= turn * dt * 1.9;
        self.pitch =
            (self.pitch + vertical * dt * 0.8).clamp(*VIEW_PITCH.start(), *VIEW_PITCH.end());
        self.focus += (p - self.focus) * (dt * 8.).min(1.);
        self.y += (feet_y + 1.1 - self.y) * (dt * 7.).min(1.);
    }
    pub fn recenter(&mut self, yaw: f32) {
        self.recenter = Some(yaw);
    }
    pub fn frame_sena_meal(&mut self, player: V2, sena: V2, meal: V2, dt: f32) {
        self.recenter = None;
        let middle = (player + sena + meal) * (1. / 3.);
        self.focus += (middle - self.focus) * (dt * 6.).min(1.);
        self.y += (height(middle) + 0.9 - self.y) * (dt * 5.).min(1.);
        let across = (meal - player).angle() + PI * 0.5;
        let side = if V2::from_angle(across).dot(V2::from_angle(self.yaw)) >= 0. {
            across
        } else {
            across + PI
        };
        self.yaw = angle_lerp(self.yaw, side, (dt * 4.).min(1.));
        self.pitch += (0.33 - self.pitch) * (dt * 4.).min(1.);
    }
    pub fn final_kill(
        &mut self,
        prey: V2,
        king: V2,
        player: V2,
        elapsed: f32,
        world: &World,
        access: Access,
    ) {
        if self.story_distance.is_none() {
            self.kill_return = Some((self.yaw, self.pitch));
        }
        self.story_distance.get_or_insert(self.distance);
        self.recenter = None;
        self.lift = 0.;
        let clear_view = |camera: &Self, king: V2| {
            let eye = camera.raylib().position;
            [prey, king].into_iter().all(|subject| {
                (1..=96).all(|step| {
                    let t = step as f32 / 96.;
                    let pos = subject + (V2::new(eye.x, eye.z) - subject) * t;
                    access.camera_clear(
                        world,
                        pos,
                        height(subject) + 0.9 + (eye.y - height(subject) - 0.9) * t,
                    )
                })
            })
        };
        if self.kill_view.is_none() {
            let facing = (king - player).angle();
            let mut best = (self.yaw, 0.82);
            let contact = prey + (king - prey).unit() * king.dist(prey).min(2.);
            // Check the entire dolly path before committing to an angle.
            'views: for pitch in [0.32, 0.48, 0.64, 0.82, 1.02] {
                for offset in 0..32 {
                    let signed = if offset % 2 == 0 {
                        offset / 2
                    } else {
                        -(offset + 1) / 2
                    };
                    let yaw = facing + 0.45 + signed as f32 * TAU / 32.;
                    let mut clear_path = true;
                    'path: for advance in 0..=8 {
                        let subject = king + (contact - king) * (advance as f32 / 8.);
                        for beat in 0..=8 {
                            self.kill_pose(
                                prey,
                                subject,
                                yaw,
                                pitch,
                                beat as f32 * Game::FINAL_KILL_DURATION / 8.,
                            );
                            self.clearance = self.distance;
                            if self.clear_distance(world, access, self.pitch, self.distance)
                                < self.distance - 0.1
                                || !clear_view(self, subject)
                            {
                                clear_path = false;
                                break 'path;
                            }
                        }
                    }
                    if clear_path {
                        best = (yaw, pitch);
                        break 'views;
                    }
                }
            }
            self.kill_view = Some((best.0, best.1));
        }
        let (yaw, pitch) = self.kill_view.unwrap();
        self.kill_pose(prey, king, yaw, pitch, elapsed);
        self.clearance = self.clear_distance(world, access, self.pitch, self.distance);
    }
    fn kill_pose(&mut self, prey: V2, king: V2, yaw: f32, pitch: f32, elapsed: f32) {
        let ease = |a: f32, b: f32| {
            let t = ((elapsed - a) / (b - a)).clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        let strike = ease(0., 1.65);
        let threat = ease(1.65, Game::FINAL_KILL_DURATION);
        self.focus = (prey + king) * 0.5 + (king - prey) * (0.35 * threat);
        self.y = height(prey).max(height(king)) + 1.1 + 0.25 * threat;
        self.distance = 13.5 - 3.3 * strike - 3. * threat;
        self.yaw = yaw + 0.16 * strike + 0.12 * threat;
        self.pitch = (pitch - 0.14 * strike).max(0.18);
    }
    pub fn end_final_kill(&mut self, dt: f32, interrupted: bool) {
        self.kill_view = None;
        if interrupted {
            self.kill_return = None;
        }
        if let Some((yaw, pitch)) = self.kill_return {
            self.yaw = angle_lerp(self.yaw, yaw, (dt * 6.).min(1.));
            self.pitch += (pitch - self.pitch) * (dt * 6.).min(1.);
        }
    }
    pub fn raylib(&self) -> r::Camera3D {
        let distance = self.distance.min(self.clearance);
        let (sin_pitch, cos_pitch) = self.view_pitch().sin_cos();
        let back = V2::from_angle(self.yaw) * (-distance * cos_pitch);
        let pos = self.focus + back;
        r::Camera3D {
            position: v([pos.x, self.y + distance * sin_pitch, pos.z]),
            target: v([self.focus.x, self.y, self.focus.z]),
            up: v([0., 1., 0.]),
            fovy: 53.,
            projection: r::CameraProjection::CAMERA_PERSPECTIVE as i32,
        }
    }
    /// Projection in the HUD's 480-pixel coordinate space, using the actual
    /// camera after terrain clearance and lift have been applied.
    pub(crate) fn project(&self, world: P, width: f32) -> (V2, f32) {
        let cam = self.raylib();
        let eye = [cam.position.x, cam.position.y, cam.position.z];
        let target = [cam.target.x, cam.target.y, cam.target.z];
        let delta = std::array::from_fn(|i| world[i] - eye[i]);
        let mut forward: P = std::array::from_fn(|i| target[i] - eye[i]);
        let length = dot3(forward, forward).sqrt();
        forward = forward.map(|v| v / length);
        let side_length = forward[0].hypot(forward[2]);
        let right = [-forward[2] / side_length, 0., forward[0] / side_length];
        let up = [
            -right[2] * forward[1],
            right[2] * forward[0] - right[0] * forward[2],
            right[0] * forward[1],
        ];
        let depth = dot3(delta, forward);
        let focal = 240. / (cam.fovy.to_radians() * 0.5).tan();
        let distance = depth.abs().max(0.01);
        (
            V2::new(
                width * 0.5 + dot3(delta, right) * focal / distance,
                240. - dot3(delta, up) * focal / distance,
            ),
            depth,
        )
    }
    fn view_pitch(&self) -> f32 {
        self.pitch + self.lift
    }
    fn clear_distance(&self, world: &World, access: Access, pitch: f32, distance: f32) -> f32 {
        let (sin_pitch, cos_pitch) = pitch.sin_cos();
        let back = V2::from_angle(self.yaw) * (-distance * cos_pitch);
        let rise = distance * sin_pitch;
        // Maintain the same maximum sample spacing for the shorter raised view.
        let samples = (distance / (10.5 / 64.)).ceil() as i32;
        for step in 1..=samples {
            let t = step as f32 / samples as f32;
            if !access.camera_clear(world, self.focus + back * t, self.y + rise * t) {
                return (distance * t - 0.3).max(0.35);
            }
        }
        distance
    }
    pub fn avoid_obstacles(&mut self, world: &World, access: Access, dt: f32) {
        const MIN_VIEW: f32 = 3.8;
        const CLOSE_VIEW: f32 = 2.6;
        const RAISED_DISTANCE: f32 = 6.5;
        let normal = self.clear_distance(world, access, self.pitch, self.distance);
        let mut best = normal;
        let mut goal = 0.;
        if normal < MIN_VIEW {
            let raised_distance = self.distance.min(RAISED_DISTANCE);
            for extra in [0.18, 0.36, 0.54, 0.72, 0.9] {
                let pitch = (self.pitch + extra).min(1.31);
                let clear = self.clear_distance(world, access, pitch, raised_distance);
                if clear > best + 0.15 {
                    best = clear;
                    goal = pitch - self.pitch;
                }
                if clear >= MIN_VIEW || pitch == 1.31 {
                    break;
                }
            }
        }
        self.lift += (goal - self.lift) * (dt * 9.).min(1.);
        let mut clear = if self.lift < 0.005 {
            self.lift = 0.;
            normal
        } else {
            self.clear_distance(
                world,
                access,
                self.view_pitch(),
                self.distance.min(RAISED_DISTANCE),
            )
        };
        // Escape a trapped view immediately if there is room above it.
        if normal < CLOSE_VIEW && best >= MIN_VIEW && goal > 0. {
            self.lift = goal;
            clear = best;
            self.clearance = clear;
        }
        if clear < self.clearance {
            self.clearance = clear;
        } else {
            self.clearance += (clear - self.clearance) * (dt * 5.).min(1.);
        }
    }
}
struct Chunk {
    mesh: r::Mesh,
    center: V2,
    ground: bool,
    radius: f32,
    bounds: Bounds,
}

impl Chunk {
    fn new(geometry: &Geometry, center: V2, radius: f32, ground: bool) -> Self {
        Self {
            mesh: geometry.upload(),
            center,
            ground,
            radius,
            bounds: Bounds::new(geometry),
        }
    }
}

struct Bounds {
    center: P,
    half: P,
}

impl Bounds {
    fn new(geometry: &Geometry) -> Self {
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for point in geometry.vertices.chunks_exact(3) {
            for i in 0..3 {
                lo[i] = lo[i].min(point[i]);
                hi[i] = hi[i].max(point[i]);
            }
        }
        Self {
            center: std::array::from_fn(|i| (lo[i] + hi[i]) * 0.5),
            half: std::array::from_fn(|i| (hi[i] - lo[i]) * 0.5),
        }
    }
}

fn dot3(a: P, b: P) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

struct View {
    eye: V2,
    y: f32,
    heading: V2,
    sin_pitch: f32,
    cos_pitch: f32,
    half_x: f32,
    half_y: f32,
    x_margin: f32,
    y_margin: f32,
    planes: [(P, P); 5],
}
impl View {
    fn new(camera: &Camera, cam: r::Camera3D, aspect: f32) -> Self {
        let (sin_pitch, cos_pitch) = camera.view_pitch().sin_cos();
        let half_y = (cam.fovy.to_radians() * 0.5).tan();
        let half_x = half_y * aspect;
        let heading = V2::from_angle(camera.yaw);
        let forward = [heading.x * cos_pitch, -sin_pitch, heading.z * cos_pitch];
        let right = [heading.z, 0., -heading.x];
        let up = [heading.x * sin_pitch, cos_pitch, heading.z * sin_pitch];
        let plane = |slope: f32, axis: P| add(forward.map(|v| v * slope), axis);
        Self {
            eye: V2::new(cam.position.x, cam.position.z),
            y: cam.position.y,
            heading,
            sin_pitch,
            cos_pitch,
            half_x,
            half_y,
            x_margin: (1. + half_x * half_x).sqrt(),
            y_margin: (1. + half_y * half_y).sqrt(),
            planes: [
                forward,
                plane(half_x, right),
                plane(half_x, right.map(|v| -v)),
                plane(half_y, up),
                plane(half_y, up.map(|v| -v)),
            ]
            .map(|normal| (normal, normal.map(f32::abs))),
        }
    }
    fn contains_bounds(&self, bounds: &Bounds) -> bool {
        let [x, y, z] = bounds.center;
        let delta = [x - self.eye.x, y - self.y, z - self.eye.z];
        // Use the furthest point of the box on each inward clip plane.
        // A small margin keeps objects on the screen edge through rounding.
        self.planes
            .iter()
            .all(|&(normal, absolute)| dot3(normal, delta) + dot3(absolute, bounds.half) >= -0.03)
    }
    fn contains_sphere(&self, pos: V2, y: f32, radius: f32) -> bool {
        let delta = pos - self.eye;
        let along = delta.dot(self.heading);
        let vertical = y - self.y;
        let depth = along * self.cos_pitch - vertical * self.sin_pitch;
        let up = along * self.sin_pitch + vertical * self.cos_pitch;
        let across = delta.x * self.heading.z - delta.z * self.heading.x;
        depth > -radius
            && across.abs() <= self.half_x * depth + radius * self.x_margin
            && up.abs() <= self.half_y * depth + radius * self.y_margin
    }
    fn nearest_depth(&self, bounds: &Bounds) -> f32 {
        let [x, y, z] = bounds.center;
        let (forward, absolute) = self.planes[0];
        dot3(forward, [x - self.eye.x, y - self.y, z - self.eye.z]) - dot3(absolute, bounds.half)
    }
}
#[cfg(test)]
mod camera_tests {
    use super::*;
    #[test]
    fn final_kill_view_sees_both_animals_from_every_player_approach() {
        let world = World::new();
        let access = Access::for_chapter(20);
        let prey = world.resolve_body(
            BOSS + (STONES[2] - BOSS).unit() * 7.,
            0.,
            Species::Gazelle.body(),
        );
        for approach in 0..16 {
            let observer = world.resolve_body(
                prey + V2::from_angle(approach as f32 * TAU / 16.) * 14.,
                0.,
                Body::LION,
            );
            let mut camera = Camera::new(observer);
            camera.yaw = (prey - observer).angle();
            for advance in 0..31 {
                let king = prey + (BOSS - prey).unit() * (7. - advance as f32 * 0.17);
                camera.final_kill(prey, king, observer, 0., &world, access);
                camera.avoid_obstacles(&world, access, 1. / 30.);
                let eye = camera.raylib().position;
                assert!(
                    camera.clearance >= 9.5,
                    "{approach}/{advance}: {}",
                    camera.clearance
                );
                for subject in [prey, king] {
                    let (screen, depth) =
                        camera.project([subject.x, height(subject) + 0.9, subject.z], 640.);
                    assert!(
                        depth > 0.
                            && (40.0..600.).contains(&screen.x)
                            && (40.0..440.).contains(&screen.z),
                        "{approach}/{advance}: {screen:?}"
                    );
                    for step in 1..=96 {
                        let t = step as f32 / 96.;
                        let pos = subject + (V2::new(eye.x, eye.z) - subject) * t;
                        assert!(
                            access.camera_clear(
                                &world,
                                pos,
                                height(subject) + 0.9 + (eye.y - height(subject) - 0.9) * t
                            ),
                            "{approach}/{advance}: view hits rock"
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn final_kill_dolly_keeps_actors_visible_and_resumes_mid_scene() {
        let world = World::new();
        let access = Access::for_chapter(20);
        let prey = world.resolve_body(
            BOSS + (STONES[2] - BOSS).unit() * 7.,
            0.,
            Species::Gazelle.body(),
        );
        let king = prey + (BOSS - prey).unit() * 2.;
        for approach in 0..16 {
            let player = prey + V2::from_angle(approach as f32 * TAU / 16.) * 14.;
            let mut camera = Camera::new(player);
            let mut previous = None;
            for step in 0..=92 {
                let elapsed = step as f32 * 0.05;
                camera.final_kill(prey, king, player, elapsed, &world, access);
                let eye = camera.raylib().position;
                assert!(camera.clearance >= camera.distance - 0.1);
                if let Some(before) = previous {
                    assert!((V2::new(eye.x, eye.z) - before).len() < 0.25);
                }
                previous = Some(V2::new(eye.x, eye.z));
                for subject in [prey, king] {
                    let (screen, depth) =
                        camera.project([subject.x, height(subject) + 0.9, subject.z], 640.);
                    assert!(
                        depth > 0.
                            && (32.0..608.).contains(&screen.x)
                            && (40.0..408.).contains(&screen.z),
                        "{approach}/{step}: {screen:?}"
                    );
                }
                if step == 60 {
                    let mut resumed = Camera::new(player);
                    resumed.final_kill(prey, king, player, elapsed, &world, access);
                    assert!((resumed.yaw - camera.yaw).abs() < 0.001);
                    assert!((resumed.distance - camera.distance).abs() < 0.001);
                }
            }
            assert!(camera.distance < 7.3);
            assert!(camera.pitch <= 0.88);
        }
    }
    #[test]
    fn hud_projection_uses_camera_depth_and_screen_right() {
        let mut camera = Camera::new(V2::new(0., 0.));
        camera.y = 2.;
        camera.pitch = 0.;
        let (center, depth) = camera.project([0., 2., 10.], 640.);
        assert_eq!(center, V2::new(320., 240.));
        assert!(depth > 0.);
        let (left, _) = camera.project([3., 2., 10.], 640.);
        let (right, _) = camera.project([-3., 2., 10.], 640.);
        assert!(left.x < center.x && right.x > center.x);
        assert!(camera.project([0., 2., -30.], 640.).1 < 0.);
        camera.yaw = std::f32::consts::FRAC_PI_2;
        assert!((camera.project([10., 2., 0.], 640.).0.x - 320.).abs() < 0.001);
        // A camera lifted or shortened by obstacles still projects its focus
        // onto the center of both the handheld and wide HUD.
        camera.pitch = 0.65;
        camera.lift = 0.4;
        camera.clearance = 3.;
        for width in [640., 853.3333] {
            let (screen, depth) = camera.project([0., 2., 0.], width);
            assert!((screen.x - width * 0.5).abs() < 0.001);
            assert!((screen.z - 240.).abs() < 0.001);
            assert!((depth - 3.).abs() < 0.001);
        }
    }
    #[test]
    fn camera_follows_airborne_altitude_and_settles_at_landing() {
        let p = CAMP + V2::new(-7., 10.5);
        let ground = height(p);
        let mut camera = Camera::new(p);
        for _ in 0..30 {
            camera.update_at_height(p, ground + 4., 0., 0., 1. / 30.);
        }
        assert!((camera.y - ground - 5.1).abs() < 0.01);
        assert_eq!(camera.focus, p);
        for _ in 0..30 {
            camera.update(p, 0., 0., 1. / 30.);
        }
        assert!((camera.y - ground - 1.1).abs() < 0.01);
    }
    #[test]
    fn orbit_never_forces_camera_back_inside_a_blocker() {
        let world = World::new();
        for center in [
            CAMP + V2::new(0., -3.),
            STONES[0] + V2::new(0., -4.),
            BOSS + V2::new(0., -5.),
        ] {
            let p = world.resolve_body(center, 0., Body::LION);
            let mut camera = Camera::new(p);
            for i in 0..180 {
                camera.yaw = i as f32 * TAU / 180.;
                camera.avoid_obstacles(&world, Access::FULL, 1. / 30.);
                let position = camera.raylib().position;
                assert!(
                    !world.camera_blocked(V2::new(position.x, position.z), position.y),
                    "camera blocked at {center:?}, angle {}",
                    camera.yaw
                );
            }
        }
    }
    #[test]
    fn camera_stays_on_the_walkable_side_of_edges_and_gates() {
        let world = World::new();
        for (chapter, center) in [
            (24, V2::new(PLAY_X - 3., PLAY_Z_POS - 3.)),
            (24, V2::new(-PLAY_X + 3., PLAY_Z_NEG + 3.)),
            (24, V2::new(PLAY_X - 3., 30.)),
            (0, V2::new(28., -31.)),
            (12, V2::new(41., -54.)),
        ] {
            let area = Access::for_chapter(chapter);
            let focus = (0..16)
                .map(|i| world.resolve_body(center * (1. - i as f32 * 0.025), 0., Body::LION))
                .find(|p| area.contains(*p) && world.body_clear(*p, 0., Body::LION))
                .unwrap();
            assert!(area.contains(focus) && world.body_clear(focus, 0., Body::LION));
            let mut camera = Camera::new(focus);
            for pitch in [0.12, 0.36, 0.92] {
                camera.pitch = pitch;
                for step in 0..72 {
                    camera.yaw = step as f32 * TAU / 72.;
                    camera.avoid_obstacles(&world, area, 1. / 30.);
                    let p = camera.raylib().position;
                    assert!(
                        area.camera_clear(&world, V2::new(p.x, p.z), p.y),
                        "camera crosses edge at chapter {chapter}, focus {focus:?}, yaw {}",
                        camera.yaw
                    );
                }
            }
        }
    }
    #[test]
    fn camera_keeps_a_legal_view_of_the_lion_beside_the_ridge_rock() {
        let world = World::new();
        let game = Game::showcase("ridge");
        let focus = world.resolve_body(game.player.pos, PI, Body::LION);
        let mut camera = Camera::new(focus);
        camera.pitch = 0.58;
        camera.yaw = 3.35;
        assert!(world.body_clear(focus, PI, Body::LION));
        assert!(camera.clear_distance(&world, game.access(), 0.58, 10.5) < 2.6);
        camera.avoid_obstacles(&world, game.access(), 1. / 30.);
        let eye = camera.raylib().position;
        assert!(
            game.access()
                .camera_clear(&world, V2::new(eye.x, eye.z), eye.y)
        );
        assert!(eye.y > height(focus) + 3.);
        assert_eq!(camera.pitch, 0.58, "keep the player's requested angle");
        camera.focus = V2::new(0., -21.);
        camera.y = height(camera.focus) + 1.1;
        for _ in 0..45 {
            camera.avoid_obstacles(&world, game.access(), 1. / 30.);
        }
        assert_eq!(
            camera.view_pitch(),
            camera.pitch,
            "restore the angle in the open"
        );
    }
    #[test]
    fn camera_clears_the_foreground_acacia_canopy_on_the_foothill() {
        let world = World::new();
        let access = Access::FULL;
        let mut camera = Camera::new(V2::new(6., -47.));
        camera.yaw = (V2::new(-8.5, -40.) - camera.focus).angle();
        let yaw = camera.yaw;
        let uncorrected = camera.raylib();
        let cast = |eye: r::Vector3, target: r::Vector3| {
            (1..=100).all(|step| {
                let t = step as f32 / 100.;
                let pos = V2::new(
                    target.x + (eye.x - target.x) * t,
                    target.z + (eye.z - target.z) * t,
                );
                access.camera_clear(&world, pos, target.y + (eye.y - target.y) * t)
            })
        };
        assert!(
            !cast(uncorrected.position, uncorrected.target),
            "initial view misses the fixture"
        );
        camera.avoid_obstacles(&world, access, 1. / 30.);
        let corrected = camera.raylib();
        assert!(cast(corrected.position, corrected.target));
        assert!(camera.clearance >= 3.8);
        assert_eq!(camera.yaw, yaw);
    }
}
pub struct Scene {
    chunks: Vec<Chunk>,
    horizon: Vec<Chunk>,
    grass: Vec<Chunk>,
    water: [Chunk; 2],
    material: r::Material,
    ground_material: r::Material,
    painted_sky: r::Texture2D,
    shader: r::Shader,
    dynamic: Geometry,
    dynamic_mesh: DynamicMesh,
    fading_animals: Geometry,
    fading_mesh: DynamicMesh,
    actor_stream: Option<crate::model_render::ActorStream>,
    shadows: Geometry,
    shadow_mesh: DynamicMesh,
    fog_loc: i32,
    light_loc: i32,
    grass_fade_loc: i32,
    terrain_loc: i32,
    water_loc: i32,
    water_offset_loc: i32,
    recovery_loc: i32,
    verdant_loc: i32,
    dither_loc: i32,
}
impl Scene {
    pub fn model_texture(&self) -> r::Texture2D {
        unsafe { (*self.material.maps).texture }
    }
    pub fn new(world: &World) -> Self {
        let mut chunks = Vec::new();
        let mut horizon = Vec::new();
        let mut grass = Vec::new();
        let mut water = Geometry::default();
        let mut spring_water = Geometry::default();
        for iz in -TILE_RADIUS..TILE_RADIUS {
            for ix in -TILE_RADIUS..TILE_RADIUS {
                let center = V2::new(ix as f32 * 24. + 12., iz as f32 * 24. + 12.);
                let mut g = Geometry::default();
                crate::model_render::prop(
                    &mut g,
                    &format!("terrain_{}_{}", ix + TILE_RADIUS, iz + TILE_RADIUS),
                    [1.; 3],
                );
                chunks.push(Chunk::new(&g, center, 18., true));
                g.clear();
                let mut blades = Geometry::default();
                for prop in world.props.iter().filter(|p| {
                    p.pos.x >= ix as f32 * 24.
                        && p.pos.x < (ix + 1) as f32 * 24.
                        && p.pos.z >= iz as f32 * 24.
                        && p.pos.z < (iz + 1) as f32 * 24.
                }) {
                    if matches!(prop.kind, PropKind::Grass | PropKind::Flower) {
                        draw_prop(&mut blades, prop);
                    } else {
                        draw_prop(&mut g, prop);
                    }
                }
                if !g.vertices.is_empty() {
                    chunks.push(Chunk::new(&g, center, 22., false));
                }
                if !blades.vertices.is_empty() {
                    grass.push(Chunk::new(&blades, center, 18., false));
                }
            }
        }
        for (surface, name) in [(&mut water, "water_0"), (&mut spring_water, "water_1")] {
            crate::model_render::prop(surface, name, [1.; 3]);
            // The water mesh follows the terrain triangles. Store the original
            // depth in the unused U coordinate so it interpolates on each face.
            for (p, uv) in surface
                .vertices
                .chunks_exact(3)
                .zip(surface.texcoords.chunks_exact_mut(2))
            {
                uv[0] = (p[1] - terrain_height(V2::new(p[0], p[2]))).max(0.);
            }
        }
        let mut lakebed = Geometry::default();
        crate::model_render::prop(&mut lakebed, "lakebed_0", [1.; 3]);
        chunks.push(Chunk::new(&lakebed, WATER, 16., true));
        let mut perimeter_models: Vec<_> = savanna_pride::models::library()
            .models
            .keys()
            .filter(|name| name.starts_with("perimeter_"))
            .collect();
        perimeter_models.sort();
        for name in perimeter_models {
            let mut g = Geometry::default();
            crate::model_render::prop(&mut g, name, [1.; 3]);
            let bounds = Bounds::new(&g);
            chunks.push(Chunk::new(
                &g,
                V2::new(bounds.center[0], bounds.center[2]),
                bounds.half[0].hypot(bounds.half[2]),
                false,
            ));
        }
        for group in world.wall.chunks(6) {
            let mut g = Geometry::default();
            boundary(&mut g, group);
            let center =
                group.iter().fold(V2::default(), |s, b| s + b.pos) * (1. / group.len() as f32);
            let radius = group
                .iter()
                .map(|b| b.pos.dist(center) + 8.)
                .fold(0f32, f32::max);
            chunks.push(Chunk::new(&g, center, radius, false));
        }
        // Scenic hills stay behind the solid perimeter.
        for i in 0..44 {
            let mut g = Geometry::default();
            let theta = i as f32 * TAU / 44.;
            let p = horizon_center(
                V2::from_angle(theta),
                HORIZON_SETBACK + (i as f32 * 3.1).sin() * 5. + 5.,
            );
            g.transform = Transform::new([p.x, 2., p.z], 0., 1.);
            crate::model_render::prop(
                &mut g,
                "horizon",
                [
                    HORIZON_RADII.x,
                    9. + (i as f32 * 1.5).sin() * 5.,
                    HORIZON_RADII.z,
                ],
            );
            horizon.push(Chunk::new(&g, p, 21., false));
        }
        let mut g = Geometry::default();
        den(&mut g);
        chunks.push(Chunk::new(&g, CAMP, 26., false));
        for (i, den) in RIVAL_DENS.iter().enumerate() {
            g.clear();
            crate::model_render::prop(&mut g, &format!("rival_den_ground_{i}"), [1.; 3]);
            chunks.push(Chunk::new(&g, den.pos, 7., false));
        }
        for (i, p) in BOUNDARY_STONES.iter().enumerate() {
            g.clear();
            g.transform = Transform::new(
                [p.x, height(*p), p.z],
                if i == 0 { 2. } else { i as f32 },
                1.,
            );
            crate::model_render::prop(&mut g, "territory_stone", [1.; 3]);
            chunks.push(Chunk::new(&g, *p, 4., false));
        }
        g.clear();
        for (offset, scale) in [
            (V2::new(-4.8, -2.1), [1.35, 0.65, 0.85]),
            (V2::new(-3.4, -3.2), [0.72, 0.42, 0.63]),
            (V2::new(-2.2, -3.8), [0.95, 0.55, 0.68]),
            (V2::new(3.8, -2.7), [0.55, 0.31, 0.76]),
            (V2::new(5.3, -1.2), [0.83, 0.46, 0.61]),
            (V2::new(4.4, 2.2), [0.48, 0.24, 0.38]),
        ] {
            let p = SPRING + offset;
            g.transform = Transform::new([p.x, height(p), p.z], offset.x, 1.);
            crate::model_render::prop(&mut g, "rock", scale);
        }
        for offset in [V2::new(-5.2, 0.9), V2::new(-3.4, 3.), V2::new(2.7, -3.3)] {
            for blade in 0..5 {
                let p = SPRING
                    + offset
                    + V2::from_angle(blade as f32 * 2.4) * (0.12 + blade as f32 * 0.06);
                g.transform = Transform::new([p.x, height(p), p.z], blade as f32, 1.);
                crate::model_render::prop(&mut g, "grass", [0.6, 1.3, 0.6]);
            }
        }
        chunks.push(Chunk::new(&g, SPRING, 9., false));
        // The shallow approaches stay open; use small, broken drifts along
        // the higher banks, rendered by the same fading pass as field grass.
        for (pool, mid, outer) in [(WATER, 5.5, 13.5), (SPRING, 4., 9.)] {
            g.clear();
            for i in 0..54 {
                let phase = i as f32 * 2.399_963;
                let radius = mid + (outer - mid) * (0.5 + 0.5 * (phase * 0.73).sin());
                let center = pool + V2::from_angle(phase) * radius;
                if (phase * 1.2).sin() < -0.50 || east_bank_trail_gap(center) < 1.65 {
                    continue;
                }
                for j in 0..3 {
                    let yaw = phase + j as f32 * 2.18;
                    let p = center + V2::from_angle(yaw) * (j as f32 * 0.47);
                    if height(p)
                        < if pool == WATER {
                            -0.54
                        } else {
                            SPRING_WATER_LEVEL + 0.13
                        }
                    {
                        continue;
                    }
                    g.transform = Transform::new([p.x, height(p), p.z], yaw, 1.);
                    crate::model_render::prop(
                        &mut g,
                        "grass",
                        [1.15, 0.78 + 0.25 * yaw.cos(), 1.15],
                    );
                }
            }
            if !g.vertices.is_empty() {
                grass.push(Chunk::new(&g, pool, outer + 2., false));
            }
        }
        let gl = unsafe { r::rlGetVersion() };
        let shader_header = if gl == 6 {
            "#version 300 es
            precision mediump float;
            in highp vec2 fragTexCoord;
            in highp vec2 worldXZ;
            in lowp vec4 fragColor;
            out vec4 finalColor;
            #define SAMPLE texture
            #define OUTPUT finalColor
            "
        } else if gl == 5 {
            "#version 100
            precision mediump float;
            varying highp vec2 fragTexCoord;
            varying highp vec2 worldXZ;
            varying lowp vec4 fragColor;
            #define SAMPLE texture2D
            #define OUTPUT gl_FragColor
            "
        } else {
            "#version 330
            in vec2 fragTexCoord;
            in vec2 worldXZ;
            in vec4 fragColor;
            out vec4 finalColor;
            #define SAMPLE texture
            #define OUTPUT finalColor
            "
        };
        let vertex_header = if gl == 6 {
            "#version 300 es\nprecision highp float;\n#define IN in\n#define OUT out"
        } else if gl == 5 {
            "#version 100\nprecision highp float;\n#define IN attribute\n#define OUT varying"
        } else {
            "#version 330\n#define IN in\n#define OUT out\n#define highp\n#define lowp"
        };
        let vertex_shader = CString::new(format!(
            "{vertex_header}
            IN vec3 vertexPosition;
            IN vec2 vertexTexCoord;
            IN vec4 vertexColor;
            uniform mat4 mvp;
            uniform highp float waterOffset;
            OUT highp vec2 fragTexCoord;
            OUT highp vec2 worldXZ;
            OUT lowp vec4 fragColor;
            void main() {{
                fragTexCoord = vertexTexCoord;
                fragColor = vertexColor;
                worldXZ = vertexPosition.xz;
                gl_Position = mvp * vec4(vertexPosition + vec3(0.0, waterOffset, 0.0), 1.0);
            }}"
        ))
        .unwrap();
        let glsl = format!(
            "{shader_header}{}",
            "
            uniform sampler2D texture0;
            uniform vec4 colDiffuse;
            uniform vec3 fogColor;
            uniform float daylight;
            uniform vec2 grassFade;
            uniform float terrainPass;
            uniform float waterPhase;
            uniform highp float waterOffset;
            uniform float ditherPass;
            uniform vec2 recovery;
            uniform float verdant;
            void main() {
                float d = 1.0 / gl_FragCoord.w;
                float fog = 0.91 * smoothstep(24.0, 112.0, d);
                if (waterPhase > 0.0) {
                    // Fade into the wet bank before the terrain intersects the
                    // surface. The same depth gradient follows seasonal water levels.
                    float depth = fragTexCoord.x + waterOffset;
                    float fade = mix(0.19, 0.082, clamp(-waterOffset / 0.40, 0.0, 1.0));
                    float cover = smoothstep(0.004, fade, depth);
                    if (cover <= 0.0) discard;
                    vec2 p = worldXZ;
                    float drift = sin(dot(p, vec2(-0.49, 0.86)) + waterPhase * 0.34);
                    float wave = sin(dot(p, vec2(1.24, 0.85)) + 1.25 * drift - waterPhase * 0.89);
                    float sheen = smoothstep(0.45, 1.0, wave) * (0.58 + 0.42 * drift);
                    float visible = 1.0 - smoothstep(14.0, 44.0, d);
                    vec3 shallow = vec3(0.43, 0.69, 0.60);
                    vec3 deep = p.x > 10.0 ? vec3(0.20, 0.57, 0.54) : vec3(0.23, 0.61, 0.57);
                    vec3 c = mix(shallow, deep, smoothstep(0.02, fade * 2.4, depth));
                    c += vec3(0.12, 0.15, 0.12) * sheen * visible * cover;
                    OUTPUT = vec4(mix(c * daylight, fogColor, fog), cover);
                    return;
                }
                vec4 texel = SAMPLE(texture0, fragTexCoord, 0.85 * terrainPass);
                if (terrainPass > 0.0) {
                    // Retain the color of the terrain material as its fine
                    // grain becomes smaller than a pixel at shallow angles.
                    float grain = smoothstep(13.0, 53.0, d);
                    texel.rgb = mix(texel.rgb, vec3(0.963, 0.945, 0.868), 0.72 * grain);
                }
                vec4 c = texel * colDiffuse * fragColor;
                if (terrainPass > 0.0) {
                    float jade = 1.0 - smoothstep(11.0, 24.0, distance(worldXZ, vec2(48.0, -12.0)));
                    float spring = 1.0 - smoothstep(7.0, 19.0, distance(worldXZ, SPRING_CENTER));
                    float green = max(jade * recovery.x, spring * recovery.y);
                    c.rgb = mix(c.rgb, c.rgb * vec3(0.70, 1.19, 0.69), green * 0.68);
                    // The ended dry season leaves the whole plain green.
                    float meadow = smoothstep(-65.0, -45.0, worldXZ.y);
                    vec3 fresh = vec3(c.r * 0.64, max(c.g, c.r * 0.92), c.b * 0.60);
                    c.rgb = mix(c.rgb, fresh, verdant * meadow * 0.65);
                }
                if (grassFade.y > 0.0) {
                    c.a *= 1.0 - smoothstep(grassFade.x, grassFade.y, d);
                    vec3 fresh = vec3(c.r * 0.60, max(c.g, c.r * 1.06), c.b * 0.58);
                    c.rgb = mix(c.rgb, fresh, verdant * 0.7);
                }
                if (ditherPass > 0.0) {
                    vec2 pixel = mod(floor(gl_FragCoord.xy), 4.0);
                    float pattern = mod(pixel.x * 8.0 + pixel.y * 12.0, 16.0)
                        + mod(floor(pixel.x * 0.5) * 2.0 + floor(pixel.y * 0.5) * 3.0, 4.0);
                    if (c.a * 16.0 < pattern + 0.5) discard;
                    c.a = 1.0;
                }
                OUTPUT = vec4(mix(c.rgb * daylight, fogColor, fog), c.a);
            }
            "
        );
        unsafe {
            let shader = r::LoadShaderFromMemory(
                vertex_shader.as_ptr(),
                CString::new(glsl.replace(
                    "SPRING_CENTER",
                    &format!("vec2({:.2}, {:.2})", SPRING.x, SPRING.z),
                ))
                .unwrap()
                .as_ptr(),
            );
            let mut material = r::LoadMaterialDefault();
            material.shader = shader;
            let atlas = include_bytes!("../assets/models/materials.png");
            let image =
                r::LoadImageFromMemory(c".png".as_ptr(), atlas.as_ptr(), atlas.len() as i32);
            let mut atlas_texture = r::LoadTextureFromImage(image);
            r::UnloadImage(image);
            r::GenTextureMipmaps(&mut atlas_texture);
            r::SetTextureFilter(
                atlas_texture,
                r::TextureFilter::TEXTURE_FILTER_TRILINEAR as i32,
            );
            (*material.maps).texture = atlas_texture;
            let mut ground_material = r::LoadMaterialDefault();
            ground_material.shader = shader;
            let bytes = include_bytes!("../assets/terrain.png");
            let mut image =
                r::LoadImageFromMemory(c".png".as_ptr(), bytes.as_ptr(), bytes.len() as i32);
            r::ImageResize(&mut image, 512, 512);
            let mut texture = r::LoadTextureFromImage(image);
            r::UnloadImage(image);
            r::GenTextureMipmaps(&mut texture);
            r::SetTextureFilter(texture, r::TextureFilter::TEXTURE_FILTER_TRILINEAR as i32);
            r::SetTextureWrap(texture, r::TextureWrap::TEXTURE_WRAP_MIRROR_REPEAT as i32);
            (*ground_material.maps).texture = texture;
            let bytes = include_bytes!("../assets/sky.png");
            let sky_img =
                r::LoadImageFromMemory(c".png".as_ptr(), bytes.as_ptr(), bytes.len() as i32);
            let painted_sky = r::LoadTextureFromImage(sky_img);
            r::UnloadImage(sky_img);
            r::SetTextureWrap(painted_sky, r::TextureWrap::TEXTURE_WRAP_REPEAT as i32);
            r::SetTextureFilter(
                painted_sky,
                r::TextureFilter::TEXTURE_FILTER_BILINEAR as i32,
            );
            let fog_loc = r::GetShaderLocation(shader, c"fogColor".as_ptr());
            let light_loc = r::GetShaderLocation(shader, c"daylight".as_ptr());
            let grass_fade_loc = r::GetShaderLocation(shader, c"grassFade".as_ptr());
            let terrain_loc = r::GetShaderLocation(shader, c"terrainPass".as_ptr());
            let water_loc = r::GetShaderLocation(shader, c"waterPhase".as_ptr());
            let water_offset_loc = r::GetShaderLocation(shader, c"waterOffset".as_ptr());
            let recovery_loc = r::GetShaderLocation(shader, c"recovery".as_ptr());
            let verdant_loc = r::GetShaderLocation(shader, c"verdant".as_ptr());
            let dither_loc = r::GetShaderLocation(shader, c"ditherPass".as_ptr());
            let mut dynamic = if std::env::var("SAVANNA_EXPAND_MESHES").is_ok_and(|v| v == "0") {
                Geometry::indexed()
            } else {
                Geometry::default()
            };
            let actor_stream = crate::model_render::ActorStream::new();
            dynamic.actors = actor_stream.as_ref().map(|_| Default::default());
            Self {
                chunks,
                horizon,
                grass,
                water: [
                    Chunk::new(&water, WATER, 12., false),
                    Chunk::new(&spring_water, SPRING, 8., false),
                ],
                material,
                ground_material,
                painted_sky,
                shader,
                dynamic,
                dynamic_mesh: DynamicMesh::default(),
                fading_animals: Geometry::indexed(),
                fading_mesh: DynamicMesh::default(),
                actor_stream,
                shadows: if std::env::var("SAVANNA_EXPAND_MESHES").is_ok_and(|v| v == "0") {
                    Geometry::indexed()
                } else {
                    Geometry::default()
                },
                shadow_mesh: DynamicMesh::default(),
                fog_loc,
                light_loc,
                grass_fade_loc,
                terrain_loc,
                water_loc,
                water_offset_loc,
                recovery_loc,
                verdant_loc,
                dither_loc,
            }
        }
    }
    pub fn draw(
        &mut self,
        game: &Game,
        world: &World,
        camera: &Camera,
        clock: f32,
        quality: u32,
        width: i32,
        height_px: i32,
        collapse: f32,
    ) {
        let storm = if matches!(game.chapter, 22 | 23) {
            0.65
        } else {
            0.
        };
        let fog = blend(0xb9d3bd, 0x9fabb2, storm);
        let cam = camera.raylib();
        let view = View::new(camera, cam, width as f32 / height_px.max(1) as f32);
        unsafe {
            r::ClearBackground(rgb(fog));
            let focal = height_px as f32 * 0.5 / view.half_y;
            let horizon_y = height_px as f32 * 0.5 - focal * camera.view_pitch().tan();
            let band = focal * 0.74;
            let span = self.painted_sky.width as f32 * view.half_x.atan() / PI;
            let src = r::Rectangle {
                x: (-camera.yaw / TAU).rem_euclid(1.) * self.painted_sky.width as f32 - span * 0.5,
                y: 0.,
                width: span,
                height: self.painted_sky.height as f32,
            };
            let top = horizon_y - band * 0.91;
            if top > 0. {
                r::DrawRectangle(
                    0,
                    0,
                    width,
                    top.ceil() as i32,
                    rgb(blend(0x77d6e4, 0x839ca8, storm)),
                );
            }
            r::DrawTexturePro(
                self.painted_sky,
                src,
                r::Rectangle {
                    x: 0.,
                    y: top,
                    width: width as f32,
                    height: band,
                },
                r::Vector2 { x: 0., y: 0. },
                0.,
                rgb(blend(0xfff9e9, 0x9daebb, storm)),
            );
            let c = rgb(fog);
            let f = [c.r as f32 / 255., c.g as f32 / 255., c.b as f32 / 255.];
            let daylight = 1. - storm * 0.08;
            let recovery = game.landscape();
            r::SetShaderValue(
                self.shader,
                self.recovery_loc,
                recovery.as_ptr().cast(),
                r::ShaderUniformDataType::SHADER_UNIFORM_VEC2 as i32,
            );
            let verdant = if game.wet_season() { 1f32 } else { 0f32 };
            r::SetShaderValue(
                self.shader,
                self.verdant_loc,
                (&verdant as *const f32).cast(),
                r::ShaderUniformDataType::SHADER_UNIFORM_FLOAT as i32,
            );
            r::SetShaderValue(
                self.shader,
                self.fog_loc,
                f.as_ptr().cast(),
                r::ShaderUniformDataType::SHADER_UNIFORM_VEC3 as i32,
            );
            r::SetShaderValue(
                self.shader,
                self.light_loc,
                (&daylight as *const f32).cast(),
                r::ShaderUniformDataType::SHADER_UNIFORM_FLOAT as i32,
            );
            r::BeginMode3D(cam);
            // 远山是可通行边界外的背景，不参与场景深度的相互争夺。
            // 在实景前绘制，也不受近景的距离裁剪阈值影响。
            r::rlDisableDepthTest();
            r::rlDisableDepthMask();
            {
                let mut pass = MeshPass::new(self.shader);
                for chunk in &self.horizon {
                    if view.contains_bounds(&chunk.bounds) {
                        pass.draw(chunk.mesh, self.material);
                    }
                }
            }
            r::rlEnableDepthMask();
            r::rlEnableDepthTest();
            let mut pass = MeshPass::new(self.shader);
            for (ground, range, material) in [
                (true, 110., self.ground_material),
                (
                    false,
                    [85., 100., 115.][quality.min(2) as usize],
                    self.material,
                ),
            ] {
                r::SetShaderValue(
                    self.shader,
                    self.terrain_loc,
                    (&(if ground { 1f32 } else { 0f32 }) as *const f32).cast(),
                    r::ShaderUniformDataType::SHADER_UNIFORM_FLOAT as i32,
                );
                for chunk in self.chunks.iter().filter(|chunk| chunk.ground == ground) {
                    let delta = chunk.center - view.eye;
                    let range = range + chunk.radius;
                    if delta.dot(delta) < range * range && view.contains_bounds(&chunk.bounds) {
                        pass.draw(chunk.mesh, material);
                    }
                }
            }
            for (i, surface) in self.water.iter().enumerate() {
                if game.water_levels()[i].is_none() {
                    continue;
                }
                let offset = game.water_offset(i);
                let mut bounds = Bounds {
                    center: surface.bounds.center,
                    half: surface.bounds.half,
                };
                bounds.center[1] += offset;
                if view.nearest_depth(&bounds) >= 100. || !view.contains_bounds(&bounds) {
                    continue;
                }
                let phase = clock + 1.;
                r::SetShaderValue(
                    self.shader,
                    self.water_offset_loc,
                    (&offset as *const f32).cast(),
                    r::ShaderUniformDataType::SHADER_UNIFORM_FLOAT as i32,
                );
                r::SetShaderValue(
                    self.shader,
                    self.water_loc,
                    (&phase as *const f32).cast(),
                    r::ShaderUniformDataType::SHADER_UNIFORM_FLOAT as i32,
                );
                pass.draw(surface.mesh, self.material);
                r::SetShaderValue(
                    self.shader,
                    self.water_offset_loc,
                    (&0f32 as *const f32).cast(),
                    r::ShaderUniformDataType::SHADER_UNIFORM_FLOAT as i32,
                );
                r::SetShaderValue(
                    self.shader,
                    self.water_loc,
                    (&0f32 as *const f32).cast(),
                    r::ShaderUniformDataType::SHADER_UNIFORM_FLOAT as i32,
                );
            }
        }
        let g = &mut self.dynamic;
        g.clear();
        let fading = &mut self.fading_animals;
        fading.clear();
        let shadows = &mut self.shadows;
        shadows.clear();
        let field_actors = game.field_actors();
        if !game.pride.cub
            && (CUB_RESCUE_CHAPTER - 1..=CUB_RESCUE_CHAPTER).contains(&game.chapter)
            && camera.focus.dist(CUB_TRACK) < 30.
        {
            cub_tracks(g);
        }
        if game.chapter == 12 {
            g.transform = Transform::default();
            let ground = |p: V2| [p.x, height(p) + 0.04, p.z];
            for segment in savanna_pride::west_threat::WEST_SCENT_TRAIL.windows(2) {
                let delta = segment[1] - segment[0];
                for i in 0..8 {
                    let p = segment[0] + delta * (i as f32 / 8.);
                    if camera.focus.dist(p) > 37. {
                        continue;
                    }
                    let side = V2::new(0.18, 0.08);
                    g.tri(
                        ground(p - side),
                        ground(p + side),
                        ground(p + V2::new(0., 0.5)),
                        0x743e31,
                    );
                }
            }
            let site = savanna_pride::west_threat::WEST_THREAT + V2::new(1., -2.);
            for i in 0..3 {
                let p = site + V2::new(i as f32 * 0.6 - 0.6, 0.);
                let q = p + V2::new(-0.15, 1.4);
                let side = V2::new(0.07, 0.);
                g.tri(ground(p), ground(q), ground(q + side), 0x6d3830);
                g.tri(ground(p), ground(q + side), ground(p + side), 0x6d3830);
            }
        }
        if matches!(game.chapter, 13 | 19 | 20) && camera.focus.dist(HERD_TRACKS[0]) < 37. {
            ridge_hoofprints(g);
            if game.chapter == 20 {
                // Fresh scrapes cross the established route to the spring.
                g.transform = Transform::default();
                let ground = |p: V2| [p.x, height(p) + 0.035, p.z];
                for i in 0..3 {
                    let p = HERD_TRACKS[0] + V2::new(i as f32 * 0.35 - 0.35, -0.6);
                    let q = p + V2::new(0.35, 1.6);
                    let side = V2::new(0.10, 0.);
                    g.tri(ground(p), ground(q), ground(q + side), 0x684831);
                    g.tri(ground(p), ground(q + side), ground(p + side), 0x684831);
                }
            }
        }
        if matches!(game.chapter, 13 | 14) {
            trail_hoofprints(g, [[HERD_TRACKS[1], PAINTED_STONES]], Some(camera.focus));
        }
        if game.chapter == 11 {
            trail_hoofprints(
                g,
                [[STONES[1] + V2::new(-4., -4.), MIGRATION_HUNT]],
                Some(camera.focus),
            );
        }
        if matches!(game.chapter, 13 | 14) || game.chapter == 15 && game.campaign.steps & 2 == 0 {
            trail_hoofprints(g, [[PAINTED_STONES, SPRING_BANK]], Some(camera.focus));
        }
        if let Some((behind, zebra, bend)) = game.herd_route() {
            if camera.focus.dist(zebra) < 34. {
                g.ground_ring(behind, 1.12, 0.12, 0xf2d784);
                g.ground_ring(bend, 1.65, 0.13, 0xdbbe77);
                herd_arrows(g, zebra, bend);
            }
        }
        if let Some(site) = game.border_claim_site()
            && site.dist(camera.focus) < 28.
            && game.border_claim_uncontested()
        {
            g.transform = Transform::default();
            g.ground_ring(
                site,
                savanna_pride::campaign::BORDER_CLAIM_RADIUS,
                0.09,
                0xdbbe77,
            );
        }
        for (i, p) in BOUNDARY_STONES.iter().enumerate() {
            let claimed = if i == 0 {
                game.chapter > 9 || game.chapter == 9 && game.campaign.steps & 1 != 0
            } else {
                game.territories[i]
            };
            g.transform = Transform::default();
            g.ground_ring(*p, 2.8, 0.12, if claimed { 0xaee4b5 } else { 0xeed094 });
            if claimed {
                g.blob(
                    [p.x, height(*p) + 3.5 + (clock * 2.).sin() * 0.15, p.z],
                    [0.16, 0.3, 0.16],
                    0xc7f3b3,
                );
            }
        }
        for i in 0..RIVAL_DENS.len() {
            let pos = game.den_pos(i);
            if pos.dist(camera.focus) > 32. {
                continue;
            }
            if let Some(state) = game.den_state(i) {
                let color = match state {
                    DenState::Guarded(_) => 0xde886d,
                    DenState::Clear => 0xd9b5ff,
                    DenState::Secured | DenState::Ally => 0xaee4b5,
                };
                g.ground_ring(pos, 2.1, 0.16, color);
            }
        }
        if game.chapter >= savanna_pride::campaign::BOSS_CHAPTER && !game.boss_dead {
            if let Some(lane) = game.animals.iter().find_map(|a| a.charge_lane()) {
                if lane.start.dist(camera.focus) < lane.length + 22. {
                    charge_marks(g, lane, world, game.access());
                }
            }
        }
        for a in &game.animals {
            let sena_gazelle = game.sena_gazelle(a.id);
            if sena_gazelle && game.chapter < 3 {
                continue;
            }
            let d = a.pos.dist(camera.focus);
            let far = if quality == 0 && a.id != HERD_ID && a.departure.is_none() {
                36.
            } else {
                55.
            };
            let opacity = ((far - d) / 8.).clamp(0., 1.)
                * if a.alive() {
                    1.
                } else {
                    (a.corpse / 1.5).clamp(0., 1.)
                };
            if !game.access().contains(a.pos) || opacity <= 0. {
                continue;
            }
            if a.species == Species::Rival
                && (a.alive() && game.boss_dead || !game.ridge_king_visible())
            {
                continue;
            }
            if let Some(strike) = a
                .melee_telegraph(world, game.access())
                .filter(|_| !game.final_kill_scene())
            {
                melee_marks(g, strike, world, game.access());
            }
            // Include feet, horns, tail, shadows and pickup markers so effects
            // remain visible at the edge of the frame.
            if !view.contains_sphere(a.pos, height(a.pos) + 1.3, 4.5) {
                continue;
            }
            let detail = if d > if quality == 0 { 22. } else { 30. } {
                0
            } else if d > if quality == 0 { 10. } else { 14. } {
                1
            } else {
                2
            };
            let mut p = Pose::animal(a, detail);
            if a.id == 40 && game.final_kill_scene() {
                let t = ((game.campaign.final_kill_clock - 0.95) / 0.7).clamp(0., 1.);
                p.attack = if (0.95..1.65).contains(&game.campaign.final_kill_clock) {
                    savanna_pride::game::BITE_CYCLE * (1. - t)
                } else {
                    0.
                };
                p.jump = (t * PI).sin().max(0.) * 0.42;
            }
            if matches!(a.id, 162 | 122) && a.departure.is_some() {
                p.phase += 0.38 * p.phase.sin();
            }
            let final_roar = a.id == 40
                && game.final_kill_scene()
                && (2.5..3.7).contains(&game.campaign.final_kill_clock);
            p.roar = a.id == 40 && game.spring_king_roaring() || final_roar;
            p.roar_phase = if final_roar {
                (game.campaign.final_kill_clock - 2.5) / 1.2
            } else {
                0.5
            };
            let shadow_start = shadows.colors.len();
            animals::shadow(shadows, &p, d);
            let g = if opacity < 1. {
                for c in shadows.colors[shadow_start..].chunks_exact_mut(4) {
                    c[3] = (c[3] as f32 * opacity) as u8;
                }
                &mut *fading
            } else {
                &mut *g
            };
            let start = g.colors.len();
            if a.picked_clean() && game.final_gazelle().is_none_or(|prey| prey.id != a.id) {
                animals::skeleton(g, &p, a.species);
            } else if let Some(i) = savanna_pride::campaign::REUNION_SISTERS
                .iter()
                .position(|&id| id == a.id)
            {
                animals::lion(g, &p, false, i as u32 + 2);
            } else if matches!(a.id, 162 | 122) {
                animals::lion(g, &p, false, 3);
            } else {
                animals::animal(g, &p, a.species);
            }
            g.transform = Transform::default();
            if a.stun > 0. {
                g.ground_ring(a.pos, 1.5 + (clock * 6.).sin() * 0.12, 0.12, 0xf2e3b6);
            }
            if !a.alive()
                && a.food > 0
                && (!sena_gazelle || game.pride.recruited && game.sena_meal_elapsed().is_none())
            {
                let y = height(a.pos) + 1.3 + (clock * 3.).sin() * 0.12;
                g.blob([a.pos.x, y, a.pos.z], [0.18, 0.3, 0.18], 0xf4d586);
            }
            if opacity < 1. {
                for c in g.colors[start..].chunks_exact_mut(4) {
                    c[3] = (c[3] as f32 * opacity) as u8;
                }
            }
        }
        if let Some(e) = &game.wild.encounter {
            let distance = e.pos.dist(camera.focus);
            if e.kind == EncounterKind::Carcass
                && distance < 44.
                && view.contains_sphere(e.pos, height(e.pos) + 1., 3.5)
            {
                let mut p = Pose::still(e.pos, 0.6, 0.84);
                p.detail = u8::from(distance < 22.);
                p.phase = clock * 0.8;
                animals::shadow(shadows, &p, distance);
                match e.kind {
                    EncounterKind::Rescue => {}
                    EncounterKind::Carcass => animals::carcass(g, &p, Species::Zebra),
                    EncounterKind::Raid | EncounterKind::LionRaid => {}
                }
            }
        }
        let lion = &game.player;
        let mut pose = Pose {
            drinking: 0.,
            drink_phase: 0.,
            pos: lion.pos,
            yaw: lion.yaw,
            scale: 1.,
            phase: lion.phase + if lion.speed < 0.2 { clock * 0.4 } else { 0. },
            speed: lion.speed,
            jump: lion.jump
                + lion
                    .bite_origin
                    .map_or(0., |_| savanna_pride::game::bite_arc(lion.attack).1),
            jump_pose: if lion.jump_prepare > 0. {
                JumpPose::Preparing(1. - lion.jump_prepare / savanna_pride::game::JUMP_PREP_TIME)
            } else if let Some(progress) = lion.jump_progress() {
                JumpPose::Airborne(progress)
            } else if lion.landing > 0. {
                JumpPose::Landing(1. - lion.landing / savanna_pride::game::JUMP_LAND_TIME)
            } else {
                JumpPose::None
            },
            dodge_pose: lion.dodge_pose(),
            attack: lion.attack,
            stalk: lion.stalking,
            roar: game.roar_animation_progress().is_some(),
            roar_phase: game.roar_animation_progress().unwrap_or(0.),
            head_rub: game
                .campaign
                .return_speaker
                .map_or(0., |member| -game.return_head_rub(member as usize)),
            dead: false,
            detail: 2,
        };
        if game.chapter == 15
            && game.campaign.steps & 2 != 0
            && game.campaign.steps & 4 == 0
            && lion.speed < 0.1
            && game.at_spring_drink_site()
        {
            pose.drinking = 1.;
            pose.drink_phase = clock / 1.8;
            pose.yaw = (savanna_pride::content::SPRING - lion.pos).angle();
        }
        animals::shadow(shadows, &pose, 0.);
        // A tight wall or lintel can still leave the camera inside the lion.
        // Keep the view clear while the lion's shadow marks its position.
        let inside_lion = cam.position.y < height(view.eye) + 2.3 + pose.jump
            && Body::LION
                .closest(lion.pos, lion.yaw, view.eye)
                .dist(view.eye)
                < 0.92;
        if !inside_lion {
            if collapse > 0. {
                animals::collapse(g, &pose, lion.coat, collapse);
            } else {
                animals::lion(g, &pose, true, lion.coat);
            }
        }
        let pride = &game.pride;
        if (pride.recruited || game.chapter == 3)
            && !game.solo_final_battle()
            && pride.pos.dist(camera.focus) < 55.
            && !field_actors.iter().any(|a| a.role == FieldRole::Sena)
        {
            let mut p = Pose::still(pride.pos, pride.yaw, 0.86);
            p.phase = pride.stride_phase + if pride.speed < 0.2 { clock * 0.5 } else { 0. };
            p.speed = pride.speed;
            p.attack = pride.strike_timer();
            p.head_rub = game.return_head_rub(0);
            p.stalk = game.sneaking_to_cub();
            if let Some((weight, phase)) = game.sena_meal_pose() {
                p.drinking = weight;
                p.drink_phase = phase;
            }
            p.detail = if p.pos.dist(camera.focus) > 24. { 0 } else { 1 };
            animals::shadow(shadows, &p, p.pos.dist(camera.focus));
            if game.hunter_resting(0) && world.rest_ground(p.pos, Body::LION.scaled(p.scale)) {
                animals::resting_lion(g, &p, false, 0);
            } else {
                animals::lion(g, &p, false, 0);
            }
        }
        if game.campaign.instinct_performance > 0. && game.cub_killed() {
            let mut fallen = Pose::still(savanna_pride::content::CUB + V2::new(1.4, -1.), 0., 0.35);
            fallen.dead = true;
            animals::fallen_cub(g, &fallen);
        }
        for actor in &field_actors {
            let opacity = ((38. - actor.pos.dist(camera.focus)) / 6.).clamp(0., 1.);
            if opacity <= 0. {
                continue;
            }
            let is_cub = actor.role == FieldRole::Cub;
            let scale = match actor.role {
                FieldRole::Cub => 0.35,
                FieldRole::Nara | FieldRole::Imani => 0.8,
                FieldRole::Kora => 0.99,
                _ => 0.86,
            };
            let mut p = Pose::still(actor.pos, actor.yaw, scale);
            p.phase = actor.phase;
            p.speed = actor.speed;
            p.stalk = actor.scrape;
            if (game.sena_drinking() && actor.role == FieldRole::Sena
                || game.chapter == 15
                    && matches!(
                        actor.role,
                        FieldRole::Sena
                            | FieldRole::Nara
                            | FieldRole::Imani
                            | FieldRole::Kora
                            | FieldRole::Cub
                    )
                    && game.campaign.steps & 6 == 2
                    && game
                        .water_actor_site(actor.role)
                        .is_some_and(|site| actor.pos.dist(site) < 0.55))
                && actor.speed < 0.1
            {
                p.drinking = 1.;
                p.drink_phase = clock / 1.8;
                p.stalk = false;
                p.yaw = (if game.chapter == 15 {
                    savanna_pride::content::SPRING
                } else {
                    WATER
                } - p.pos)
                    .angle();
            }
            if game.campaign.instinct_performance > 0. {
                if actor.role == FieldRole::Nara {
                    p.stalk = true;
                    p.yaw = (savanna_pride::content::CUB + V2::new(1.4, -1.) - p.pos).angle();
                }
            }
            p.attack = if actor.scrape && !is_cub {
                (clock * 1.6).fract() * 0.25
            } else {
                0.
            };
            p.head_rub = game.return_head_rub(match actor.role {
                FieldRole::Sena => 0,
                FieldRole::Nara => 1,
                FieldRole::Imani => 2,
                FieldRole::Kora => 3,
                _ => 4,
            });
            if actor.role == FieldRole::Sena && game.campaign.instinct_performance > 2.6 {
                p.attack = 0.3;
            }
            p.detail = if p.pos.dist(camera.focus) > 24. { 0 } else { 1 };
            let shadow_start = shadows.colors.len();
            animals::shadow(shadows, &p, p.pos.dist(camera.focus));
            let actor_geometry = if opacity < 1. { &mut *fading } else { &mut *g };
            let start = actor_geometry.colors.len();
            if is_cub {
                animals::cub(actor_geometry, &p);
            } else {
                let resting = match actor.role {
                    FieldRole::Sena => game.hunter_resting(0),
                    FieldRole::Nara => game.hunter_resting(1),
                    FieldRole::Imani => game.hunter_resting(2),
                    FieldRole::Kora => game.hunter_resting(3),
                    _ => false,
                };
                (if resting && world.rest_ground(p.pos, Body::LION.scaled(p.scale)) {
                    animals::resting_lion
                } else {
                    animals::lion
                })(
                    actor_geometry,
                    &p,
                    false,
                    match actor.role {
                        FieldRole::Sena => 0,
                        FieldRole::Imani => 2,
                        FieldRole::Kora | FieldRole::Keeper => 3,
                        _ => 1,
                    },
                );
            }
            if opacity < 1. {
                for c in actor_geometry.colors[start..].chunks_exact_mut(4) {
                    c[3] = (c[3] as f32 * opacity) as u8;
                }
                for c in shadows.colors[shadow_start..].chunks_exact_mut(4) {
                    c[3] = (c[3] as f32 * opacity) as u8;
                }
            }
        }
        if let Some((pos, to)) = game.story_guide() {
            if !field_actors.iter().any(|a| a.role == FieldRole::Nara)
                && pos.dist(camera.focus) < 32.
            {
                let mut p = Pose::still(pos, (to - pos).angle(), 0.8);
                p.detail = 1;
                p.phase = clock * 6.;
                p.speed = if game.guide_walking() { 4.2 } else { 0. };
                animals::shadow(shadows, &p, pos.dist(camera.focus));
                animals::lion(g, &p, false, 1);
            }
        }
        {
            for i in (1..4).filter(|&i| {
                game.hunter_available(i)
                    && (!game.hunter_on_mission(i) || game.mission_hunt(i))
                    && !field_actors.iter().any(|a| {
                        a.role == [FieldRole::Nara, FieldRole::Imani, FieldRole::Kora][i - 1]
                    })
            }) {
                {
                    let companion = &pride.companions[i - 1];
                    if companion.pos.dist(camera.focus) < 45.
                        && view.contains_sphere(companion.pos, height(companion.pos) + 1.2, 3.5)
                    {
                        let mut p = Pose::still(companion.pos, companion.yaw, Companion::scale(i));
                        p.phase = companion.stride_phase
                            + if companion.speed < 0.2 {
                                clock * 0.5
                            } else {
                                0.
                            };
                        p.speed = companion.speed;
                        p.attack = companion.strike_timer();
                        p.head_rub = game.return_head_rub(i);
                        p.stalk = game.sneaking_to_cub();
                        p.detail = if companion.pos.dist(camera.focus) > 24. {
                            0
                        } else {
                            1
                        };
                        animals::shadow(shadows, &p, p.pos.dist(camera.focus));
                        if game.hunter_resting(i)
                            && world.rest_ground(p.pos, Body::LION.scaled(p.scale))
                        {
                            animals::resting_lion(g, &p, false, i as u32);
                        } else {
                            animals::lion(g, &p, false, i as u32);
                        }
                    }
                }
            }
        }
        if game.chapter == 15
            && game.campaign.steps & 2 == 0
            && SPRING_BANK.dist(camera.focus) < 24.
        {
            g.transform = Transform::default();
            wet_rock_trail(g);
        }
        g.transform = Transform::default();
        if let Some(progress) = game.roar_animation_progress() {
            let radius = 0.5 + progress * 12.;
            g.ground_ring(lion.pos, radius, 0.1, 0xead6a7);
        }
        for spark in &game.sparks {
            let color = if spark.kind == Event::Hurt {
                0xe78665
            } else {
                0xf7dfa6
            };
            for i in 0..6 {
                let a = i as f32 * TAU / 6.;
                let radius = (0.7 - spark.life) * 2.;
                g.blob(
                    [
                        spark.pos.x + a.sin() * radius,
                        height(spark.pos) + spark.height,
                        spark.pos.z + a.cos() * radius,
                    ],
                    [0.055, 0.09, 0.055],
                    color,
                );
            }
        }
        // Gentle dust and seed motes give still scenes a sense of scale.
        for i in 0..if quality > 0 { 18 } else { 6 } {
            let t = clock * 0.12 + i as f32 * 2.4;
            let p = camera.focus + V2::new(t.sin() * 13., (t * 0.77).cos() * 13.);
            g.blob(
                [p.x, height(p) + 1.5 + (t * 2.).sin(), p.z],
                [0.018, 0.03, 0.018],
                0xeedba1,
            );
        }
        g.pad_uv();
        shadows.pad_uv();
        self.dynamic_mesh.draw(g, self.material);
        if let (Some(stream), Some(batch)) = (&mut self.actor_stream, &g.actors) {
            stream.draw(batch, self.material);
        }
        if !fading.vertices.is_empty() {
            fading.pad_uv();
            unsafe {
                let set = |value: f32| {
                    r::SetShaderValue(
                        self.shader,
                        self.dither_loc,
                        (&value as *const f32).cast(),
                        r::ShaderUniformDataType::SHADER_UNIFORM_FLOAT as i32,
                    )
                };
                set(1.);
                self.fading_mesh.draw(fading, self.material);
                set(0.);
            }
        }
        unsafe {
            // Depth test against rocks, actors and water, but neither overlay
            // writes depth; overlapping shadows and fading grass stay stable.
            r::rlDisableDepthMask();
            self.shadow_mesh.draw(shadows, self.material);
            // Fade blades before their tapered tips resolve to whole-pixel
            // flashes; terrain still carries the low-frequency grass color.
            let fade = [[10., 24.], [13., 30.], [17., 36.]][quality.min(2) as usize];
            r::SetShaderValue(
                self.shader,
                self.grass_fade_loc,
                fade.as_ptr().cast(),
                r::ShaderUniformDataType::SHADER_UNIFORM_VEC2 as i32,
            );
            let mut pass = MeshPass::new(self.shader);
            for chunk in &self.grass {
                if view.nearest_depth(&chunk.bounds) < fade[1]
                    && view.contains_bounds(&chunk.bounds)
                {
                    pass.draw(chunk.mesh, self.material);
                }
            }
            drop(pass);
            r::SetShaderValue(
                self.shader,
                self.grass_fade_loc,
                [0f32, 0.].as_ptr().cast(),
                r::ShaderUniformDataType::SHADER_UNIFORM_VEC2 as i32,
            );
            r::rlEnableDepthMask();
            r::EndMode3D();
        }
    }
}
fn strike_mark(g: &mut Geometry, a: V2, b: V2, access: Access) {
    let v = b - a;
    let side = V2::new(v.z, -v.x).unit() * 0.105;
    let corners = [a - side, b - side, b + side, a + side];
    if corners
        .into_iter()
        .all(|p| access.contains(p) && p.x >= -PLAY_X && p.z <= PLAY_Z_POS)
    {
        let [a, b, c, d] = corners.map(|p| [p.x, height(p) + 0.11, p.z]);
        g.quad(a, b, c, d, 0xf1936c);
    }
}
fn melee_marks(g: &mut Geometry, strike: MeleeStrike, world: &World, access: Access) {
    if !world.melee_clear(strike.from, strike.nose) {
        return;
    }
    g.transform = Transform::default();
    let side = V2::new(-strike.forward.z, strike.forward.x);
    let front = strike.nose + strike.forward * strike.radius;
    for sign in [-1., 1.] {
        let edge = side * ((strike.radius + 0.35) * sign);
        let wing = strike.nose + edge;
        let tail = wing - strike.forward * 1.6;
        if world.melee_clear(strike.from, wing) && world.melee_clear(strike.from, front) {
            strike_mark(g, front, wing, access);
            strike_mark(g, wing, tail, access);
        }
    }
}
fn charge_marks(g: &mut Geometry, lane: ChargeLane, world: &World, access: Access) {
    g.transform = Transform::default();
    let side = V2::new(-lane.forward.z, lane.forward.x);
    for step in 0..7 {
        let d = 1.9 + step as f32 * 2.;
        if d + 0.7 >= lane.length {
            break;
        }
        let nose = lane.start + lane.forward * (d + 0.7);
        if !world.melee_clear(lane.start, nose) {
            break;
        }
        for sign in [-1., 1.] {
            let edge = side * (lane.half_width * sign);
            strike_mark(
                g,
                nose + edge,
                nose + edge - lane.forward * 0.7 - side * (sign * 0.47),
                access,
            );
        }
    }
}

fn cub_tracks(g: &mut Geometry) {
    g.transform = Transform::default();
    let forward = (CUB - CUB_TRACK).unit();
    let side = V2::new(forward.z, -forward.x);
    let ground = |p: V2| [p.x, height(p) + 0.025, p.z];
    for i in 0..8 {
        let zig = if i % 2 == 0 { -0.34 } else { 0.34 };
        let center = CUB_TRACK + forward * (i as f32 * 1.55 - 2.) + side * zig;
        // A low, flat pad and four toes; each corner follows the terrain.
        for (x, z, w, l) in [
            (0., -0.08, 0.22, 0.16),
            (-0.22, 0.12, 0.065, 0.082),
            (-0.078, 0.218, 0.07, 0.088),
            (0.078, 0.218, 0.07, 0.088),
            (0.22, 0.12, 0.065, 0.082),
        ] {
            let pad = center + side * x + forward * z;
            let rim = |step| {
                let t = step as f32 * TAU / 6.;
                ground(pad + side * (t.cos() * w) + forward * (t.sin() * l))
            };
            for step in 0..6 {
                g.tri(ground(pad), rim(step + 1), rim(step), 0x8b7046);
            }
        }
    }
}
fn ridge_hoofprints(g: &mut Geometry) {
    trail_hoofprints(
        g,
        [
            [NORTH_TRAIL_START, HERD_TRACKS[0]],
            HERD_TRACKS,
            [HERD_TRACKS[1], RIDGE_RENDEZVOUS],
        ],
        None,
    );
}
fn trail_hoofprints(
    g: &mut Geometry,
    segments: impl IntoIterator<Item = [V2; 2]>,
    focus: Option<V2>,
) {
    g.transform = Transform::default();
    let ground = |p: V2| [p.x, height(p) + 0.035, p.z];
    for [a, b] in segments {
        let forward = (b - a).unit();
        let side = V2::new(forward.z, -forward.x);
        let count = (a.dist(b) / 1.9).round() as usize;
        for i in 0..count {
            let step = a
                + forward * ((i as f32 + 0.5) * a.dist(b) / count as f32)
                + side * if i % 2 == 0 { 0.36 } else { -0.36 };
            if focus.is_some_and(|p| p.dist(step) > 34.) {
                continue;
            }
            for sign in [-1., 1.] {
                let hoof = step + side * (sign * 0.11);
                g.quad(
                    ground(hoof - side * 0.08 - forward * 0.16),
                    ground(hoof - side * 0.10 + forward * 0.16),
                    ground(hoof + side * 0.10 + forward * 0.16),
                    ground(hoof + side * 0.08 - forward * 0.16),
                    0x684832,
                );
            }
        }
    }
}
fn herd_arrows(g: &mut Geometry, zebra: V2, bend: V2) {
    let forward = (bend - zebra).unit();
    let side = V2::new(forward.z, -forward.x);
    let height_at = |p: V2| [p.x, height(p) + 0.025, p.z];
    for gap in [2.3, 4.2] {
        if zebra.dist(bend) < gap + 0.5 {
            continue;
        }
        let tip = zebra + forward * gap;
        let tail = tip - forward * 0.78;
        g.tri(
            height_at(tip),
            height_at(tail - side * 0.46),
            height_at(tail + side * 0.46),
            0xddb669,
        );
    }
}
fn wet_rock_trail(g: &mut Geometry) {
    let forward = (SPRING_BANK - PAINTED_STONES).unit();
    let side = V2::new(forward.z, -forward.x);
    for i in 0..8 {
        let p = PAINTED_STONES
            + (SPRING_BANK - PAINTED_STONES) * ((i as f32 + 1.) / 9.)
            + side * (i as f32 * 1.2).sin() * 0.28;
        let point = |x, z| {
            let q = p + side * x + forward * z;
            [q.x, height(q) + 0.015, q.z]
        };
        g.quad(
            point(-0.16, -0.42),
            point(-0.28, 0.29),
            point(0.17, 0.44),
            point(0.29, -0.25),
            0x796e55,
        );
    }
}
fn den(g: &mut Geometry) {
    g.transform = Transform::new([CAMP.x, height(CAMP), CAMP.z], 0., 1.);
    crate::model_render::prop(g, "den", [1.; 3]);
    g.transform = Transform::default();
}
fn boundary(g: &mut Geometry, wall: &[WallBoulder]) {
    for boulder in wall {
        g.transform = Transform::new(
            [boulder.pos.x, height(boulder.pos), boulder.pos.z],
            boulder.yaw,
            boulder.scale,
        );
        crate::model_render::prop(
            g,
            "ridge_rock",
            if boulder.tall {
                [3.6 / 3.1, 7.1 / 4., 3.3 / 2.8]
            } else {
                [1.; 3]
            },
        );
    }
    g.transform = Transform::default();
}
fn draw_prop(g: &mut Geometry, p: &Prop) {
    g.transform = Transform::new([p.pos.x, height(p.pos), p.pos.z], p.yaw, p.scale);
    let name = match p.kind {
        PropKind::Acacia => "acacia",
        PropKind::Bush => "bush",
        PropKind::Rock => "rock",
        PropKind::PaintedRock => "painted_rock",
        PropKind::Grass => "grass",
        PropKind::Flower => "flower",
        PropKind::Bone => "bone",
    };
    let first = g.colors.len();
    let mix = landscape(p.pos);
    let stem = if matches!(p.kind, PropKind::Grass | PropKind::Flower) {
        1. + 0.32 * mix.shore - 0.22 * mix.ridge
    } else {
        1.
    };
    crate::model_render::prop(g, name, [1., stem, 1.]);
    for c in g.colors[first..].chunks_exact_mut(4) {
        let warmth = 0.94 + p.tint * 0.10;
        c[0] = (c[0] as f32 * warmth).min(255.) as u8;
        c[1] = (c[1] as f32 * (1. - mix.ridge * 0.07 + mix.shore * 0.04)).min(255.) as u8;
    }
}
impl Drop for Scene {
    fn drop(&mut self) {
        unsafe {
            for c in self.chunks.iter().chain(&self.grass).chain(&self.horizon) {
                r::UnloadMesh(c.mesh);
            }
            for surface in &self.water {
                r::UnloadMesh(surface.mesh);
            }
            // Material owns its maps, the separately-owned shader is unloaded once.
            self.material.shader = r::Shader {
                id: r::rlGetShaderIdDefault(),
                locs: r::rlGetShaderLocsDefault(),
            };
            self.ground_material.shader = self.material.shader;
            r::UnloadMaterial(self.ground_material);
            r::UnloadMaterial(self.material);
            r::UnloadTexture(self.painted_sky);
            r::UnloadShader(self.shader);
        }
    }
}
