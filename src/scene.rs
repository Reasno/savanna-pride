use crate::{
    animals::{self, JumpPose, Pose},
    geometry::*,
    lake,
};
use raylib_sys as r;
use savanna_pride::{
    campaign::{Access, CUB_RESCUE_CHAPTER},
    content::*,
    game::{ChargeLane, Companion, Event, Game, MeleeStrike, Species},
    math::*,
    pride::Duty,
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
    clearance: f32,
    lift: f32,
    recenter: Option<f32>,
}
impl Camera {
    pub fn new(p: V2) -> Self {
        Self {
            yaw: 0.,
            pitch: 0.36,
            focus: p,
            y: height(p) + 1.1,
            distance: 10.5,
            clearance: 10.5,
            lift: 0.,
            recenter: None,
        }
    }
    pub fn update(&mut self, p: V2, turn: f32, vertical: f32, dt: f32) {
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
        self.y += (height(p) + 1.1 - self.y) * (dt * 7.).min(1.);
    }
    pub fn recenter(&mut self, yaw: f32) {
        self.recenter = Some(yaw);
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
        if clear < CLOSE_VIEW && best >= MIN_VIEW && goal > 0. {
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
            let focus = area.move_body(&world, center, 0., center, 0., Body::LION).0;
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
    fn herding_camera_clears_the_foreground_acacia_canopy() {
        let world = World::new();
        let game = Game::showcase("journey-herd");
        let mut camera = Camera::new(game.player.pos);
        camera.yaw = (game.objective_pos() - camera.focus).angle();
        let yaw = camera.yaw;
        let uncorrected = camera.raylib();
        let cast = |eye: r::Vector3, target: r::Vector3| {
            (1..=100).all(|step| {
                let t = step as f32 / 100.;
                let pos = V2::new(
                    target.x + (eye.x - target.x) * t,
                    target.z + (eye.z - target.z) * t,
                );
                game.access()
                    .camera_clear(&world, pos, target.y + (eye.y - target.y) * t)
            })
        };
        assert!(
            !cast(uncorrected.position, uncorrected.target),
            "initial view misses the fixture"
        );
        camera.avoid_obstacles(&world, game.access(), 1. / 30.);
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
    shader: r::Shader,
    dynamic: Geometry,
    dynamic_mesh: DynamicMesh,
    shadows: Geometry,
    shadow_mesh: DynamicMesh,
    fog_loc: i32,
    light_loc: i32,
    grass_fade_loc: i32,
    terrain_loc: i32,
    water_loc: i32,
}
impl Scene {
    pub fn new(world: &World) -> Self {
        let mut chunks = Vec::new();
        let mut horizon = Vec::new();
        let mut grass = Vec::new();
        let mut water = Geometry::default();
        let mut spring_water = Geometry::default();
        for iz in -4..4 {
            for ix in -4..4 {
                let center = V2::new(ix as f32 * 24. + 12., iz as f32 * 24. + 12.);
                let mut g = Geometry::default();
                for z in 0..12 {
                    for x in 0..12 {
                        let px = ix as f32 * 24. + x as f32 * 2.;
                        let pz = iz as f32 * 24. + z as f32 * 2.;
                        let p = V2::new(px, pz);
                        let corners = [
                            p,
                            p + V2::new(0., 2.),
                            p + V2::new(2., 2.),
                            p + V2::new(2., 0.),
                        ];
                        let points = corners.map(|p| [p.x, height(p), p.z]);
                        if let Some(level) = lake::cell_level(corners) {
                            let surface = if level == savanna_pride::world::SPRING_WATER_LEVEL {
                                &mut spring_water
                            } else {
                                &mut water
                            };
                            lake::bank_and_water(&mut g, surface, points, level, ground_color);
                        } else {
                            g.painted_quad(points, corners.map(ground_color));
                        }
                    }
                }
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
        for side in 0..perimeter().len() {
            let a = perimeter()[side];
            let delta = perimeter()[(side + 1) % perimeter().len()] - a;
            let pieces = (delta.len() / 5.).ceil() as usize;
            let point = |i: usize| a + delta * (i as f32 / pieces as f32);
            for start in (0..pieces).step_by(6) {
                let mut g = Geometry::default();
                let end = (start + 6).min(pieces);
                for i in start..end {
                    cliff_face(&mut g, point(i), point(i + 1), 1.);
                }
                let first = point(start);
                let last = point(end);
                chunks.push(Chunk::new(
                    &g,
                    (first + last) * 0.5,
                    first.dist(last) * 0.5 + 4.,
                    false,
                ));
            }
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
            g.smooth_ellipsoid(
                [p.x, 2., p.z],
                [
                    HORIZON_RADII.x,
                    9. + (i as f32 * 1.5).sin() * 5.,
                    HORIZON_RADII.z,
                ],
                if p.z < 0. { 0x788b85 } else { 0xa9b5a0 },
                4,
                7,
            );
            horizon.push(Chunk::new(&g, p, 21., false));
        }
        let mut g = Geometry::default();
        den(&mut g);
        chunks.push(Chunk::new(&g, CAMP, 9., false));
        for (i, p) in STONES.iter().enumerate() {
            g.clear();
            g.transform = Transform::new([p.x, height(*p), p.z], i as f32, 1.);
            g.blob([0., 0.4, 0.], [1.7, 0.65, 1.35], 0xa5865c);
            g.blob([0., 1.65, 0.], [0.8, 1.6, 0.56], 0xc6ab78);
            for j in 0..3 {
                g.beam(
                    [-0.3 + j as f32 * 0.28, 1.4, 0.52],
                    [-0.3 + j as f32 * 0.28, 2.1, 0.52],
                    0.045,
                    0.045,
                    0x7f5f40,
                    5,
                );
            }
            chunks.push(Chunk::new(&g, *p, 4., false));
        }
        let shader_header = if cfg!(any(feature = "gizlet-os", target_os = "emscripten")) {
            "#version 100
            precision highp float;
            varying vec2 fragTexCoord;
            varying vec4 fragColor;
            #define SAMPLE texture2D
            #define OUTPUT gl_FragColor
            "
        } else {
            "#version 330
            in vec2 fragTexCoord;
            in vec4 fragColor;
            out vec4 finalColor;
            #define SAMPLE texture
            #define OUTPUT finalColor
            "
        };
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
            void main() {
                float d = 1.0 / gl_FragCoord.w;
                float fog = smoothstep(32.0, 100.0, d);
                if (waterPhase > 0.0) {
                    // Broad waves shade the same opaque surface. Their
                    // contrast falls toward the bank and in the distance.
                    vec2 p = fragTexCoord * 12.0;
                    float wave = sin(dot(p, vec2(1.24, 0.85)) - waterPhase * 0.89)
                        + 0.46 * sin(dot(p, vec2(-0.57, 1.70)) + waterPhase * 0.65);
                    vec3 c = fragColor.rgb
                        + vec3(0.018, 0.032, 0.025) * wave * fragColor.a
                            * (1.0 - smoothstep(14.0, 48.0, d));
                    OUTPUT = vec4(mix(c * daylight, fogColor, fog), 1.0);
                    return;
                }
                vec4 texel = SAMPLE(texture0, fragTexCoord, 0.85 * terrainPass);
                if (terrainPass > 0.0) {
                    // Retain the color of the terrain material as its fine
                    // grain becomes smaller than a pixel at shallow angles.
                    float grain = smoothstep(13.0, 53.0, d);
                    texel.rgb = mix(texel.rgb, vec3(0.990, 0.911, 0.769), 0.74 * grain);
                }
                vec4 c = texel * colDiffuse * fragColor;
                if (grassFade.y > 0.0) {
                    c.a *= 1.0 - smoothstep(grassFade.x, grassFade.y, d);
                }
                OUTPUT = vec4(mix(c.rgb * daylight, fogColor, fog), c.a);
            }
            "
        );
        unsafe {
            let shader =
                r::LoadShaderFromMemory(std::ptr::null(), CString::new(glsl).unwrap().as_ptr());
            let mut material = r::LoadMaterialDefault();
            material.shader = shader;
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
            let fog_loc = r::GetShaderLocation(shader, c"fogColor".as_ptr());
            let light_loc = r::GetShaderLocation(shader, c"daylight".as_ptr());
            let grass_fade_loc = r::GetShaderLocation(shader, c"grassFade".as_ptr());
            let terrain_loc = r::GetShaderLocation(shader, c"terrainPass".as_ptr());
            let water_loc = r::GetShaderLocation(shader, c"waterPhase".as_ptr());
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
                shader,
                dynamic: Geometry::default(),
                dynamic_mesh: DynamicMesh::default(),
                shadows: Geometry::default(),
                shadow_mesh: DynamicMesh::default(),
                fog_loc,
                light_loc,
                grass_fade_loc,
                terrain_loc,
                water_loc,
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
        let dusk = ((game.time / 720. * TAU - 1.3).sin() + 1.) * 0.5;
        let fog = blend(0xc8d6bb, 0xcbb48e, dusk * 0.75);
        let sky = blend(0x77abaf, 0x8e9a9c, dusk * 0.8);
        let cam = camera.raylib();
        let view = View::new(camera, cam, width as f32 / height_px.max(1) as f32);
        unsafe {
            r::DrawRectangleGradientV(0, 0, width, height_px / 2, rgb(sky), rgb(fog));
            r::DrawRectangle(0, height_px / 2, width, height_px / 2, rgb(fog));
            let c = rgb(fog);
            let f = [c.r as f32 / 255., c.g as f32 / 255., c.b as f32 / 255.];
            let daylight = 1. - dusk * 0.13;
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
            for surface in &self.water {
                if view.nearest_depth(&surface.bounds) >= 100.
                    || !view.contains_bounds(&surface.bounds)
                {
                    continue;
                }
                let phase = clock + 1.;
                r::SetShaderValue(
                    self.shader,
                    self.water_loc,
                    (&phase as *const f32).cast(),
                    r::ShaderUniformDataType::SHADER_UNIFORM_FLOAT as i32,
                );
                pass.draw(surface.mesh, self.material);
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
        let shadows = &mut self.shadows;
        shadows.clear();
        if !game.pride.cub
            && (CUB_RESCUE_CHAPTER - 1..=CUB_RESCUE_CHAPTER).contains(&game.chapter)
            && camera.focus.dist(CUB_TRACK) < 30.
        {
            cub_tracks(g);
        }
        if (18..=20).contains(&game.chapter) && camera.focus.dist(HERD_TRACKS[0]) < 37. {
            ridge_hoofprints(g);
        }
        if let Some((behind, zebra, bend)) = game.herd_route() {
            if camera.focus.dist(zebra) < 34. {
                g.ground_ring(behind, 1.12, 0.12, 0xf2d784);
                g.ground_ring(bend, 1.65, 0.13, 0xdbbe77);
                herd_arrows(g, zebra, bend);
            }
        }
        for (i, p) in STONES.iter().enumerate() {
            g.transform = Transform::default();
            g.ground_ring(
                *p,
                2.8,
                0.12,
                if game.territories[i] {
                    0xaee4b5
                } else {
                    0xeed094
                },
            );
            if game.territories[i] {
                g.blob(
                    [p.x, height(*p) + 3.5 + (clock * 2.).sin() * 0.15, p.z],
                    [0.16, 0.3, 0.16],
                    0xc7f3b3,
                );
            }
        }
        for (i, den) in RIVAL_DENS.iter().enumerate() {
            if den.pos.dist(camera.focus) > 32. {
                continue;
            }
            if let Some(state) = game.den_state(i) {
                let color = match state {
                    DenState::Guarded(_) => 0xde886d,
                    DenState::Clear => 0xd9b5ff,
                    DenState::Secured | DenState::Ally => 0xaee4b5,
                };
                g.ground_ring(den.pos, 2.1, 0.16, color);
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
            let d = a.pos.dist(camera.focus);
            if !game.access().contains(a.pos)
                || d > if quality == 0 { 36. } else { 55. }
                || (!a.alive() && a.corpse == 0.)
            {
                continue;
            }
            if a.species == Species::Rival
                && (a.alive() && game.boss_dead
                    || game.chapter < savanna_pride::campaign::BOSS_CHAPTER)
            {
                continue;
            }
            if let Some(strike) = a.melee_telegraph(world, game.access()) {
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
            let p = Pose {
                pos: a.pos,
                yaw: a.yaw,
                scale: if a.species == Species::Rival {
                    1.28
                } else if a.id == savanna_pride::wild::CACHE_REMAINS_ID {
                    0.84
                } else {
                    1.
                },
                phase: a.phase,
                speed: a.speed,
                jump: a.strike_lift(),
                jump_pose: JumpPose::None,
                attack: if a.charge > 0. {
                    (a.charge * 0.75).min(0.52)
                } else {
                    a.strike_timer()
                },
                stalk: a.windup > 0. && a.strike_timer() == 0.,
                roar: false,
                dead: !a.alive(),
                detail,
            };
            animals::shadow(shadows, &p, d);
            if a.picked_clean() {
                animals::skeleton(g, &p, a.species);
            } else {
                animals::animal(g, &p, a.species);
            }
            g.transform = Transform::default();
            if a.stun > 0. {
                g.ground_ring(a.pos, 1.5 + (clock * 6.).sin() * 0.12, 0.12, 0xf2e3b6);
            }
            if !a.alive() && a.food > 0 {
                let y = height(a.pos) + 1.3 + (clock * 3.).sin() * 0.12;
                g.blob([a.pos.x, y, a.pos.z], [0.18, 0.3, 0.18], 0xf4d586);
            }
        }
        if let Some(e) = &game.wild.encounter {
            let distance = e.pos.dist(camera.focus);
            if e.kind != EncounterKind::Raid
                && distance < 44.
                && view.contains_sphere(e.pos, height(e.pos) + 1., 3.5)
            {
                let mut p = Pose::still(e.pos, 0.6, 0.84);
                p.detail = u8::from(distance < 22.);
                p.phase = clock * 0.8;
                animals::shadow(shadows, &p, distance);
                match e.kind {
                    EncounterKind::Rescue => {
                        p.stalk = game.encounter_alive() > 0;
                        animals::lion(g, &p, false, 2);
                    }
                    EncounterKind::Carcass => animals::carcass(g, &p, Species::Zebra),
                    EncounterKind::Raid => {}
                }
            }
        }
        let lion = &game.player;
        let pose = Pose {
            pos: lion.pos,
            yaw: lion.yaw,
            scale: 1.,
            phase: lion.phase + if lion.speed < 0.2 { clock * 0.4 } else { 0. },
            speed: lion.speed,
            jump: lion.jump
                + lion
                    .bite_origin
                    .map_or(0., |_| savanna_pride::game::bite_arc(lion.attack).1),
            jump_pose: if let Some(progress) = lion.jump_progress() {
                JumpPose::Airborne(progress)
            } else if lion.landing > 0. {
                JumpPose::Landing(1. - lion.landing / savanna_pride::game::JUMP_LAND_TIME)
            } else {
                JumpPose::None
            },
            attack: lion.attack,
            stalk: lion.stalking,
            roar: lion.roar > 5.2,
            dead: false,
            detail: 2,
        };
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
        if pride.pos.dist(camera.focus) < 55. {
            let mut p = Pose::still(pride.pos, pride.yaw, 0.86);
            p.phase = clock * 5.;
            p.speed = pride.speed;
            p.attack = pride.strike_timer();
            p.stalk = game.sneaking_to_cub();
            p.detail = if p.pos.dist(camera.focus) > 24. { 0 } else { 1 };
            animals::shadow(shadows, &p, p.pos.dist(camera.focus));
            animals::lion(g, &p, false, 0);
        }
        let cub_pos = if pride.cub {
            if game.chapter == 23 {
                game.campaign.guide
            } else if game.chapter == 22 {
                DISCOVERIES[5].0
            } else {
                CAMP + V2::new(2. + (clock * 0.5).sin() * 0.8, -1.5 + (clock * 0.5).cos())
            }
        } else {
            CUB
        };
        if (pride.cub || game.chapter >= CUB_RESCUE_CHAPTER - 1)
            && game.access().contains(cub_pos)
            && cub_pos.dist(camera.focus) < 45.
        {
            let lead = game.story_guide().filter(|_| game.chapter == 23);
            let mut p = Pose::still(
                cub_pos,
                lead.map_or(clock * 0.5 + PI / 2., |(from, to)| (to - from).angle()),
                0.35 + pride.cub_stage() as f32 * 0.11,
            );
            p.phase = clock * 7.;
            p.stalk = !pride.cub;
            p.speed = if lead.is_some() {
                if game.guide_walking() { 4.2 } else { 0. }
            } else if !pride.cub {
                0.
            } else {
                1.
            };
            p.detail = if cub_pos.dist(camera.focus) > 24. {
                0
            } else {
                1
            };
            animals::shadow(shadows, &p, p.pos.dist(camera.focus));
            animals::lion(g, &p, false, 1);
        }
        if let Some((pos, to)) = game.story_guide() {
            if game.chapter != 23 && pos.dist(camera.focus) < 32. {
                let mut p = Pose::still(pos, (to - pos).angle(), 0.8);
                p.detail = 1;
                p.phase = clock * 6.;
                p.speed = if game.guide_walking() { 4.2 } else { 0. };
                animals::shadow(shadows, &p, pos.dist(camera.focus));
                animals::lion(g, &p, false, 1);
            }
        }
        {
            for i in (1..4).filter(|&i| game.hunter_available(i) && !game.hunter_on_mission(i)) {
                if matches!(game.duty(i), Duty::Hunt | Duty::Guard) {
                    let companion = &pride.companions[i - 1];
                    if companion.pos.dist(camera.focus) < 45.
                        && view.contains_sphere(companion.pos, height(companion.pos) + 1.2, 3.5)
                    {
                        let mut p = Pose::still(companion.pos, companion.yaw, Companion::scale(i));
                        p.phase = clock * 5.;
                        p.speed = companion.speed;
                        p.attack = companion.strike_timer();
                        p.stalk = game.sneaking_to_cub();
                        p.detail = if companion.pos.dist(camera.focus) > 24. {
                            0
                        } else {
                            1
                        };
                        animals::shadow(shadows, &p, p.pos.dist(camera.focus));
                        animals::lion(g, &p, i == 3, 1);
                    }
                    continue;
                }
                let duty = game.active_duty(i);
                let from = CAMP + V2::new(-8. + (i - 1) as f32 * 7., -4.);
                let route = if duty == Duty::Forage {
                    game.forage_route(i, None)
                } else {
                    None
                };
                let to = match duty {
                    Duty::Forage if route.is_some() => route.unwrap().0,
                    Duty::Guard => CAMP + V2::new(4., -8.),
                    _ => CAMP + V2::new(-1. + i as f32 * 1.3, -3.),
                };
                let phase = (game.time / (from.dist(to) * 0.67) + i as f32 * 0.29).fract();
                let mix = 1. - (2. * phase - 1.).abs();
                let dir = if phase < 0.5 { to - from } else { from - to };
                let yaw = dir.angle();
                let scale = if i == 3 { 0.99 } else { 0.8 };
                let path = if route.is_some() {
                    from + (to - from) * mix
                } else {
                    to
                };
                if path.dist(camera.focus) > 27. {
                    continue;
                }
                let pos = world.resolve_body(path, yaw, Body::LION.scaled(scale));
                if pos.dist(camera.focus) < 25. && view.contains_sphere(pos, height(pos) + 1.2, 3.5)
                {
                    let mut p = Pose::still(pos, yaw, scale);
                    p.detail = 0;
                    p.phase = clock * 5.;
                    p.speed = if route.is_some() { 2.8 } else { 0. };
                    animals::lion(g, &p, i == 3, 1);
                    if phase >= 0.5 && route.is_some() {
                        g.transform = Transform::default();
                        let head = pos + dir.unit() * 1.45;
                        g.blob(
                            [head.x, height(head) + 1., head.z],
                            [0.21, 0.11, 0.27],
                            0x935a44,
                        );
                    }
                }
            }
        }
        g.transform = Transform::default();
        if game.choosing_water() {
            g.ground_ring(SIDE_SPRING, 2.0, 0.12, 0xe4bc70);
        }
        if game.access().contains(SPRING) && SPRING.dist(camera.focus) < 65. {
            for (offset, scale) in [
                (V2::new(-4.8, -2.1), [1.35, 0.65, 0.85]),
                (V2::new(-3.4, -3.2), [0.72, 0.42, 0.63]),
                (V2::new(-2.2, -3.8), [0.95, 0.55, 0.68]),
                (V2::new(3.8, -2.7), [0.55, 0.31, 0.76]),
                (V2::new(5.3, -1.2), [0.83, 0.46, 0.61]),
                (V2::new(4.4, 2.2), [0.48, 0.24, 0.38]),
            ] {
                let p = SPRING + offset;
                g.blob([p.x, height(p) + scale[1] * 0.35, p.z], scale, 0x8b7961);
            }
            for (cluster, offset) in [V2::new(-5.2, 0.9), V2::new(-3.4, 3.), V2::new(2.7, -3.3)]
                .into_iter()
                .enumerate()
            {
                for blade in 0..5 {
                    let p = SPRING
                        + offset
                        + V2::from_angle(blade as f32 * 2.4) * (0.12 + blade as f32 * 0.06);
                    let h = 0.55 + ((blade + cluster * 2) % 4) as f32 * 0.16;
                    let y = height(p);
                    g.tri(
                        [p.x - 0.07, y, p.z],
                        [p.x + 0.07, y, p.z],
                        [p.x + 0.14, y + h, p.z + 0.08],
                        0x657f48,
                    );
                    g.tri(
                        [p.x, y, p.z + 0.07],
                        [p.x, y, p.z - 0.07],
                        [p.x - 0.06, y + h * 0.88, p.z + 0.17],
                        0x789052,
                    );
                }
            }
        }
        if game.chapter == savanna_pride::campaign::OPEN_SLOPE
            && game.campaign.site > 0
            && SPRING_BANK.dist(camera.focus) < 24.
        {
            wet_rock_trail(g);
        }
        if game.chapter == 13 || game.chapter == 16 {
            let bank = SPRING + V2::new(-3., -3.);
            if bank.dist(camera.focus) < 27. {
                for (i, scale) in [0.86, 0.36, 0.33].into_iter().enumerate() {
                    let mut p = Pose::still(
                        bank + V2::new(i as f32 * 1.9, -(i as f32) * 0.8),
                        0.8,
                        scale,
                    );
                    p.detail = 1;
                    p.phase = clock;
                    animals::lion(g, &p, false, 2);
                }
            }
        }
        if game.chapter == 20 {
            let scout = RIDGE_RENDEZVOUS + V2::new(-1.1, 0.8);
            let distance = scout.dist(camera.focus);
            if distance < 34. && view.contains_sphere(scout, height(scout) + 1., 3.) {
                let mut pose = Pose::still(scout, (lion.pos - scout).angle(), 0.83);
                pose.phase = clock * 0.4;
                pose.detail = u8::from(distance < 22.);
                animals::shadow(shadows, &pose, distance);
                let coat = if game.campaign.pact == savanna_pride::campaign::WaterPact::Shared {
                    2
                } else {
                    1
                };
                animals::lion(g, &pose, false, coat);
            }
        }
        g.transform = Transform::default();
        let area = game.access();
        for (p, q) in area.ridge_segments() {
            if ((p + q) * 0.5).dist(camera.focus) < 40. {
                cliff_face(g, p, q, 0.64);
            }
        }
        g.transform = Transform::default();
        if lion.roar > 5. {
            let radius = (6. - lion.roar) * 10.;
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
        self.dynamic_mesh.draw(g, self.material);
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
    g.transform = Transform::default();
    let ground = |p: V2| [p.x, height(p) + 0.035, p.z];
    for [a, b] in [
        [NORTH_TRAIL_START, HERD_TRACKS[0]],
        HERD_TRACKS,
        [HERD_TRACKS[1], RIDGE_RENDEZVOUS],
    ] {
        let forward = (b - a).unit();
        let side = V2::new(forward.z, -forward.x);
        let count = (a.dist(b) / 1.9).round() as usize;
        for i in 0..count {
            let step = a
                + forward * ((i as f32 + 0.5) * a.dist(b) / count as f32)
                + side * if i % 2 == 0 { 0.36 } else { -0.36 };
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
fn ground_color(p: V2) -> u32 {
    let mix = landscape(p);
    let patch = (1. + (p.x * 0.09).sin() * (p.z * 0.13).cos()) * 0.5;
    let grassland = blend(0xbaaf70, 0xc7b97a, patch);
    let sandstone = blend(0xb58450, 0xbfa070, patch);
    let lakebank = blend(0xa5ab6d, 0xc2b780, patch);
    let base = blend(blend(grassland, sandstone, mix.ridge), lakebank, mix.shore);
    let wear = ((3.4 - east_bank_trail_gap(p)) / 2.1).clamp(0., 1.);
    blend(base, blend(0xb09262, 0xc3a16c, patch), wear * 0.65)
}
fn cliff_face(g: &mut Geometry, from: V2, to: V2, rise: f32) {
    let tangent = (to - from).unit();
    let outside = V2::new(tangent.z, -tangent.x);
    let ridge_y = |p: V2| {
        rise * (2.75
            + (p.x * 0.28 + p.z * 0.35).sin() * 0.78
            + (p.x * 0.44 - p.z * 0.63).sin() * 0.3)
    };
    let point = |p: V2, h: f32| [p.x, height(p) + h, p.z];
    let a = point(from, -0.7);
    let b = point(to, -0.7);
    let a_step = point(from, ridge_y(from) * 0.48);
    let b_step = point(to, ridge_y(to) * 0.48);
    let av = point(from + outside * 1.1, ridge_y(from));
    let bv = point(to + outside * 1.1, ridge_y(to));
    let back_a = from + outside * 4.1;
    let back_b = to + outside * 4.1;
    let stone = |p| blend(ground_color(p), 0xa27c5a, 0.48);
    let base_a = ground_color(from);
    let base_b = ground_color(to);
    let seam_a = stone(from);
    let seam_b = stone(to);
    let cap_a = blend(seam_a, 0xc8a47b, 0.35);
    let cap_b = blend(seam_b, 0xc8a47b, 0.35);
    g.painted_quad([a, b, b_step, a_step], [base_a, base_b, seam_b, seam_a]);
    g.painted_quad([a_step, b_step, bv, av], [seam_a, seam_b, cap_b, cap_a]);
    g.painted_quad(
        [
            av,
            bv,
            point(back_b, ridge_y(back_b) + 0.20),
            point(back_a, ridge_y(back_a) + 0.20),
        ],
        [cap_a, cap_b, ground_color(back_b), ground_color(back_a)],
    );
}
fn den(g: &mut Geometry) {
    g.transform = Transform::new([CAMP.x, height(CAMP), CAMP.z], 0., 1.);
    g.blob([-3.1, 1.2, 1.7], [2.1, 2.5, 2.3], 0xb59a6e);
    g.blob([3.1, 1.15, 1.7], [1.8, 2.1, 2.4], 0xac9067);
    g.blob([0., 3.5, 2.4], [4.5, 1.05, 2.2], 0xc2a779);
    g.blob([0., 1.25, 3.5], [2.8, 1.7, 0.5], 0x6b634b);
    for i in 0..10 {
        let a = i as f32 * TAU / 10.;
        g.beam(
            [a.sin() * 1.6, 0.1, 1. + a.cos()],
            [a.sin() * 1.9, 0.12, 1. + a.cos() * 1.4],
            0.05,
            0.025,
            0xcfb876,
            5,
        );
    }
    g.transform = Transform::default();
}
fn boundary(g: &mut Geometry, wall: &[WallBoulder]) {
    for boulder in wall {
        g.transform = Transform::new(
            [boulder.pos.x, height(boulder.pos), boulder.pos.z],
            boulder.yaw,
            boulder.scale,
        );
        let ridge = landscape(boulder.pos).ridge;
        let base = blend(0xa59266, 0xac7750, ridge);
        let light = blend(0xc0ab80, 0xc49564, ridge);
        if boulder.tall {
            g.rock([3.6, 3.3], 7.1, boulder.yaw, blend(base, light, 0.25));
        } else {
            g.rock([3.1, 2.8], 4., boulder.yaw, blend(base, light, 0.35));
        }
    }
    g.transform = Transform::default();
}
fn draw_prop(g: &mut Geometry, p: &Prop) {
    g.transform = Transform::new([p.pos.x, height(p.pos), p.pos.z], p.yaw, p.scale);
    let mix = landscape(p.pos);
    match p.kind {
        PropKind::Acacia => {
            g.beam([0., 0., 0.], [0.24, 2.6, 0.], 0.23, 0.14, 0x786143, 7);
            let leaf = blend(
                blend(blend(0x617b52, 0x829052, p.tint), 0x9c8d55, mix.ridge * 0.6),
                0x607b4a,
                mix.shore * 0.65,
            );
            for branch in ACACIA_BRANCHES {
                g.beam([0.24, 2.3, 0.], branch, 0.15, 0.055, 0x786143, 5);
                let [(center, radii), (crown, crown_radii)] = acacia_leaves(branch);
                g.blob(center, radii, leaf);
                g.blob(crown, crown_radii, blend(leaf, 0xb3bb74, 0.25));
            }
        }
        PropKind::PaintedRock => g.painted_rock([1.17, 0.97], 1.39, p.tint, 0xc9a27a),
        PropKind::Rock => {
            g.rock(
                [1.17, 0.97],
                1.39,
                p.tint,
                blend(
                    blend(0xa59266, 0xc0ab80, p.tint),
                    blend(0xac7750, 0xc49564, p.tint),
                    mix.ridge,
                ),
            );
        }
        PropKind::Bush => {
            g.blob(
                [0., 0.36, 0.],
                [0.9, 0.65, 0.7],
                blend(
                    blend(blend(0x7b8950, 0xa4a462, p.tint), 0x9a8454, mix.ridge * 0.7),
                    0x69874e,
                    mix.shore * 0.7,
                ),
            );
            g.blob([0.48, 0.24, 0.3], [0.6, 0.42, 0.6], 0x929755);
        }
        PropKind::Grass | PropKind::Flower => {
            let c = if p.kind == PropKind::Flower {
                0xc2bd81
            } else {
                blend(
                    blend(blend(0xa49e5f, 0xc5b874, p.tint), 0x9d854f, mix.ridge * 0.7),
                    0x728350,
                    mix.shore * 0.75,
                )
            };
            let c = blend(blend(ground_color(p.pos), 0x807048, 0.18), c, 0.6);
            let stem = 1. + 0.32 * mix.shore - 0.22 * mix.ridge;
            for i in 0..3 {
                let x = i as f32 * 0.15 - 0.15;
                g.grass_blade(
                    [
                        [x - 0.075, -0.04, 0.],
                        [x + 0.075, -0.04, 0.],
                        [x + 0.12, stem * (0.45 + i as f32 * 0.14), 0.08],
                    ],
                    c,
                );
                g.grass_blade(
                    [
                        [0., -0.04, x + 0.075],
                        [0., -0.04, x - 0.075],
                        [-0.08, stem * (0.4 + i as f32 * 0.13), x + 0.1],
                    ],
                    c,
                );
            }
            if p.kind == PropKind::Flower {
                g.blob([0.2, 0.5, 0.], [0.1, 0.075, 0.1], 0xf0dc9f);
            }
        }
        PropKind::Bone => {
            g.beam([0., 0.08, -1.], [0., 1.2, -0.3], 0.13, 0.1, 0xe1d4ad, 6);
            g.beam([0., 1.2, -0.3], [0., 1.35, 0.5], 0.1, 0.09, 0xe1d4ad, 6);
            g.beam([0., 1.35, 0.5], [0., 0.1, 1.], 0.09, 0.05, 0xe1d4ad, 6);
        }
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
            r::UnloadShader(self.shader);
        }
    }
}
