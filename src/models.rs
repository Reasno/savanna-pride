//! Blender-exported, indexed meshes and sampled skeletal actions.
//! No graphics context is needed to load, inspect or animate the asset library.
use std::{collections::HashMap, sync::OnceLock};

pub type Point = [f32; 3];
pub type Matrix = [f32; 12];
pub const IDENTITY: Matrix = [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0.];
pub const MAX_BONES: usize = 32;
/// Neck children in the exported male lion rigs.
pub const LION_MANE_BONES: [usize; 4] = [6, 7, 8, 9];

#[derive(Clone, Copy)]
pub struct Vertex {
    pub position: Point,
    pub normal: Point,
    pub uv: [f32; 2],
    pub color: [u8; 4],
    pub bones: [u8; 4],
    pub weights: [u8; 4],
}
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}
pub struct Clip {
    pub looping: bool,
    pub frames: Vec<Vec<Matrix>>,
}
pub struct Model {
    pub lods: [Mesh; 3],
    pub bones: usize,
    pub clips: HashMap<String, Clip>,
}
pub struct Library {
    pub models: HashMap<String, Model>,
}

struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.0.len() < n {
            return Err("Truncated Blender model archive".into());
        }
        let (head, tail) = self.0.split_at(n);
        self.0 = tail;
        Ok(head)
    }
    fn byte(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
    fn word(&mut self) -> Result<usize, String> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()) as usize)
    }
    fn count(&mut self) -> Result<usize, String> {
        let n = u32::from_le_bytes(self.take(4)?.try_into().unwrap()) as usize;
        if n > 1_000_000 {
            return Err("Invalid Blender mesh size".into());
        }
        Ok(n)
    }
    fn float(&mut self) -> Result<f32, String> {
        let f = f32::from_le_bytes(self.take(4)?.try_into().unwrap());
        if !f.is_finite() {
            return Err("Non-finite Blender asset value".into());
        }
        Ok(f)
    }
    fn string(&mut self) -> Result<String, String> {
        let n = self.word()?;
        String::from_utf8(self.take(n)?.to_vec()).map_err(|_| "Invalid model name".into())
    }
}
impl Library {
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        let mut r = Reader(bytes);
        if r.take(4)? != b"SPM3" {
            return Err("Unsupported Blender model archive".into());
        }
        let mut models = HashMap::new();
        for _ in 0..r.word()? {
            let name = r.string()?;
            let bones = r.byte()? as usize;
            if bones > MAX_BONES {
                return Err("Bone budget exceeded".into());
            }
            let mut lods = Vec::new();
            for _ in 0..3 {
                let vertices_count = r.count()?;
                let index_count = r.count()?;
                if vertices_count == 0 || index_count % 3 != 0 {
                    return Err("Empty or incomplete Blender mesh".into());
                }
                let mut vertices = Vec::with_capacity(vertices_count);
                for _ in 0..vertices_count {
                    let position = [r.float()?, r.float()?, r.float()?];
                    let normal = [r.float()?, r.float()?, r.float()?];
                    let uv = [r.float()?, 1. - r.float()?];
                    let color = r.take(4)?.try_into().unwrap();
                    let vertex_bones: [u8; 4] = r.take(4)?.try_into().unwrap();
                    let weights: [u8; 4] = r.take(4)?.try_into().unwrap();
                    if weights.iter().map(|&v| v as u16).sum::<u16>() != 255
                        || vertex_bones.iter().any(|&b| b as usize >= bones.max(1))
                    {
                        return Err("Invalid skinning weights".into());
                    }
                    vertices.push(Vertex {
                        position,
                        normal,
                        uv,
                        color,
                        bones: vertex_bones,
                        weights,
                    });
                }
                let mut indices = Vec::with_capacity(index_count);
                for _ in 0..index_count {
                    let i = r.count()?;
                    if i >= vertices_count {
                        return Err("Blender mesh index outside vertex buffer".into());
                    }
                    indices.push(i as u32);
                }
                lods.push(Mesh { vertices, indices });
            }
            let mut clips = HashMap::new();
            for _ in 0..r.byte()? {
                let clip = r.string()?;
                let count = r.word()?;
                let looping = r.byte()? != 0;
                if count < 2 || bones == 0 {
                    return Err("Invalid Blender action".into());
                }
                let mut frames = Vec::with_capacity(count);
                for _ in 0..count {
                    let mut frame = Vec::with_capacity(bones);
                    for _ in 0..bones {
                        let mut matrix = IDENTITY;
                        for value in &mut matrix {
                            *value = r.float()?;
                        }
                        frame.push(matrix);
                    }
                    frames.push(frame);
                }
                if clips.insert(clip, Clip { looping, frames }).is_some() {
                    return Err("Duplicate Blender action".into());
                }
            }
            let model = Model {
                lods: lods.try_into().ok().unwrap(),
                bones,
                clips,
            };
            if models.insert(name, model).is_some() {
                return Err("Duplicate Blender asset".into());
            }
        }
        if !r.0.is_empty() {
            return Err("Unexpected data after Blender assets".into());
        }
        Ok(Self { models })
    }
}
pub fn library() -> &'static Library {
    static LIBRARY: OnceLock<Library> = OnceLock::new();
    LIBRARY.get_or_init(|| {
        Library::decode(&crate::assets::read("models/savanna.spm"))
            .expect("The packaged Blender model library must pass the asset audit")
    })
}
pub fn get(name: &str) -> &'static Model {
    library()
        .models
        .get(name)
        .unwrap_or_else(|| panic!("Missing Blender model: {name}"))
}
impl Model {
    pub fn mesh(&self, detail: u8) -> &Mesh {
        &self.lods[(2 - detail.min(2)) as usize]
    }
    pub fn sample(&self, clip: &str, t: f32, output: &mut [Matrix; MAX_BONES]) {
        let clip = &self.clips[clip];
        let count = clip.frames.len();
        let frame = if clip.looping {
            t.rem_euclid(1.) * count as f32
        } else {
            t.clamp(0., 1.) * (count - 1) as f32
        };
        let a = (frame.floor() as usize).min(count - 1);
        let b = if clip.looping {
            (a + 1) % count
        } else {
            (a + 1).min(count - 1)
        };
        let weight = frame - a as f32;
        for (bone, matrix) in output[..self.bones].iter_mut().enumerate() {
            for (i, value) in matrix.iter_mut().enumerate() {
                let from = clip.frames[a][bone][i];
                *value = from + (clip.frames[b][bone][i] - from) * weight;
            }
        }
    }
}
pub fn transform(m: &Matrix, p: Point, direction: bool) -> Point {
    std::array::from_fn(|i| {
        m[i * 4] * p[0]
            + m[i * 4 + 1] * p[1]
            + m[i * 4 + 2] * p[2]
            + if direction { 0. } else { m[i * 4 + 3] }
    })
}
pub fn deform(v: &Vertex, matrices: &[Matrix; MAX_BONES]) -> (Point, Point) {
    let first = &matrices[v.bones[0] as usize];
    let p = transform(first, v.position, false);
    let n = transform(first, v.normal, true);
    if v.weights[0] == 255 {
        return (p, n);
    }
    let weight = |i: usize| v.weights[i] as f32 * (1. / 255.);
    let mut position = p.map(|x| x * weight(0));
    let mut normal = n.map(|x| x * weight(0));
    for i in 1..4 {
        if v.weights[i] == 0 {
            break;
        }
        let m = &matrices[v.bones[i] as usize];
        let p = transform(m, v.position, false);
        let n = transform(m, v.normal, true);
        for axis in 0..3 {
            position[axis] += p[axis] * weight(i);
            normal[axis] += n[axis] * weight(i);
        }
    }
    (position, normal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camp_keeps_the_meeting_ground_open_and_the_soil_above_terrain() {
        use crate::{content::CAMP, math::V2, world::height};
        let mesh = get("den").mesh(2);
        assert!(mesh.indices.len() / 3 <= 3000);
        assert!(
            mesh.vertices.iter().any(|v| {
                v.position[0].abs() < 3.1 && v.position[2] >= 6. && v.position[1] > 4.8
            }),
            "the panorama deck must remain an elevated camp landmark"
        );
        let base = height(CAMP);
        let mut soil_triangles = 0;
        for triangle in mesh.indices.chunks_exact(3) {
            let vertices: [&Vertex; 3] =
                std::array::from_fn(|i| &mesh.vertices[triangle[i] as usize]);
            for vertex in vertices {
                let [x, y, z] = vertex.position;
                assert!(x.abs() <= 16.5 && z.abs() <= 24.5 && y.is_finite());
                assert!(
                    !(x.abs() < 1.5 && z < 1.5 && (0.4..3.5).contains(&y)),
                    "the meeting ground must have no overhead rock"
                );
            }
            let on_soil = vertices.iter().all(|v| {
                let [x, y, z] = v.position;
                let offset = y + base - height(CAMP + V2::new(x, z));
                (0.035..0.095).contains(&offset)
            });
            if on_soil {
                soil_triangles += 1;
                assert!(vertices.iter().all(|v| v.normal[1] > 0.8));
            }
        }
        assert!(
            soil_triangles > 30,
            "the three resting patches must be present"
        );
    }
    #[test]
    fn cliff_textures_stay_inside_the_sandstone_island() {
        let mut checked = 0;
        for (name, model) in &library().models {
            if !name.starts_with("perimeter_") && !name.starts_with("barrier_") {
                continue;
            }
            for mesh in &model.lods {
                for vertex in &mesh.vertices {
                    let [u, v] = vertex.uv;
                    assert!(
                        (12. / 4096. - 1e-7..=244. / 4096. + 1e-7).contains(&u)
                            && (524. / 4096. - 1e-7..=756. / 4096. + 1e-7).contains(&v),
                        "{name}: cliff samples outside sandstone: {u}, {v}"
                    );
                }
                checked += 1;
            }
        }
        assert!(checked > 0);
    }

    #[test]
    fn camp_wall_texture_preserves_area_and_scale() {
        let mesh = get("den").mesh(2);
        let mut checked = 0;
        for triangle in mesh.indices.chunks_exact(3) {
            let vertices: [&Vertex; 3] =
                std::array::from_fn(|i| &mesh.vertices[triangle[i] as usize]);
            let center: [f32; 3] =
                std::array::from_fn(|i| vertices.iter().map(|v| v.position[i]).sum::<f32>() / 3.);
            if center[0] >= -7.
                || center[2] >= 8.
                || !(0.4..2.8).contains(&center[1])
                || vertices.iter().any(|v| v.uv[0] < 0.25)
            {
                continue;
            }
            let [a, b, c] = vertices.map(|v| v.uv);
            let area = ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs();
            assert!(area > 1e-8, "rock UV triangle collapsed at {center:?}");
            let densities: [f32; 3] = std::array::from_fn(|i| {
                let (a, b) = (vertices[i], vertices[(i + 1) % 3]);
                let meters = a
                    .position
                    .iter()
                    .zip(b.position)
                    .map(|(x, y)| (x - y).powi(2))
                    .sum::<f32>()
                    .sqrt();
                let pixels = ((a.uv[0] - b.uv[0]) * 4096.).hypot((a.uv[1] - b.uv[1]) * 4096.);
                pixels / meters
            });
            let lo = densities.into_iter().fold(f32::INFINITY, f32::min);
            let hi = densities.into_iter().fold(0., f32::max);
            assert!(
                lo > 3. && hi / lo < 2.5,
                "rock texture stretched at {center:?}: {densities:?}"
            );
            checked += 1;
        }
        assert!(checked > 0, "the visible camp wall must be checked");
    }
    #[test]
    fn camp_flank_mesh_matches_the_support_surface() {
        use crate::{content::CAMP, world};
        let mesh = get("den").mesh(2);
        let base = world::terrain_height(CAMP);
        for &face in world::camp_rock_faces() {
            let points = face.map(|i| {
                let p = world::camp_rock_vertices()[i];
                [p[0] - CAMP.x, p[1] - base, p[2] - CAMP.z]
            });
            assert!(
                mesh.indices.chunks_exact(3).any(|triangle| {
                    points.iter().all(|p| {
                        triangle.iter().any(|&i| {
                            mesh.vertices[i as usize]
                                .position
                                .iter()
                                .zip(p)
                                .all(|(a, b)| (a - b).abs() < 0.0001)
                        })
                    })
                }),
                "the support triangle must be drawn at the same height"
            );
        }
    }

    #[test]
    fn archive_rejects_truncated_or_unknown_data() {
        let bytes = crate::assets::read("models/savanna.spm");
        for end in [0, 3, 8, bytes.len() / 2, bytes.len() - 1] {
            assert!(Library::decode(&bytes[..end]).is_err());
        }
        assert!(Library::decode(b"SPM0").is_err());
    }
    #[test]
    fn every_animal_has_lods_and_complete_finite_actions() {
        for name in [
            "lion",
            "lion_king",
            "lioness",
            "gazelle",
            "zebra",
            "warthog",
            "buffalo",
            "hyena",
            "giraffe",
            "elephant",
            "cub",
        ] {
            let model = get(name);
            let budget = if matches!(name, "lion" | "lion_king") {
                12500
            } else if matches!(name, "lioness" | "cub") {
                9000
            } else {
                4500
            };
            assert!(model.lods[0].indices.len() / 3 <= budget, "{name}");
            assert!(model.lods[2].indices.len() < model.lods[1].indices.len());
            assert!(model.lods[1].indices.len() < model.lods[0].indices.len());
            let mut clips = vec![
                "idle", "walk", "run", "stalk", "bite", "roar", "air", "land",
            ];
            if matches!(name, "lion" | "lion_king") {
                clips.extend([
                    "prepare",
                    "dodge_left",
                    "dodge_right",
                    "dodge_back",
                    "dodge_forward",
                ]);
            }
            if matches!(
                name,
                "gazelle" | "zebra" | "warthog" | "buffalo" | "lioness" | "cub"
            ) {
                clips.push("drink");
            }
            for clip in clips {
                let mut matrices = [IDENTITY; MAX_BONES];
                for i in 0..=32 {
                    model.sample(clip, i as f32 / 32., &mut matrices);
                    for v in &model.lods[0].vertices {
                        let (p, n) = deform(v, &matrices);
                        assert!(
                            p.into_iter()
                                .chain(n)
                                .all(|x| x.is_finite() && x.abs() < 12.),
                            "{name} {clip} {i}: {p:?}"
                        );
                    }
                }
                if model.clips[clip].looping {
                    let mut end = [IDENTITY; MAX_BONES];
                    model.sample(clip, 0., &mut matrices);
                    model.sample(clip, 1., &mut end);
                    assert_eq!(matrices, end, "{name}: {clip} must wrap continuously");
                }
            }
        }
    }
    #[test]
    fn blender_terrain_matches_game_collision_and_regions_remain_open() {
        use crate::{game::Game, math::V2, world};
        for (name, model) in &library().models {
            if name.starts_with("terrain_") {
                for v in &model.lods[0].vertices {
                    let [x, y, z] = v.position;
                    assert!(
                        (y - world::terrain_height(V2::new(x, z))).abs() < 0.0001,
                        "{name} at ({x}, {z})"
                    );
                }
            }
        }
        for chapter in [0, 6, 12] {
            let mut game = Game::new(1);
            game.chapter = chapter;
            assert!(game.access().ridge_segments().is_empty());
        }
    }

    #[test]
    fn every_terrain_and_water_triangle_faces_up() {
        for (name, model) in &library().models {
            if !name.starts_with("terrain_") && !name.starts_with("water_") {
                continue;
            }
            let mesh = model.mesh(2);
            for face in mesh.indices.chunks_exact(3) {
                let [a, b, c] =
                    [face[0], face[1], face[2]].map(|i| mesh.vertices[i as usize].position);
                let up = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]);
                assert!(
                    up >= 0.,
                    "{name}: reversed face would expose the sky through the ground"
                );
            }
        }
    }

    #[test]
    fn giraffe_idle_keeps_hooves_planted_and_forelegs_under_the_shoulders() {
        let model = get("giraffe");
        let mut reference = [IDENTITY; MAX_BONES];
        model.sample("idle", 0., &mut reference);
        for i in 0..=96 {
            let mut matrices = [IDENTITY; MAX_BONES];
            model.sample("idle", i as f32 / 96., &mut matrices);
            for mesh in &model.lods {
                for v in mesh
                    .vertices
                    .iter()
                    .filter(|v| v.weights[0] == 255 && [9, 13, 21, 25].contains(&v.bones[0]))
                {
                    let position = deform(v, &matrices).0;
                    let rest = deform(v, &reference).0;
                    assert!(
                        (0..3).all(|j| (position[j] - rest[j]).abs() < 0.001),
                        "idle frame {i}: a planted hoof moved"
                    );
                    assert!(position[1] >= -0.035, "hoof sinks below ground");
                }
            }
            for (upper, lower, side) in [(6, 7, -1.), (10, 11, 1.)] {
                let hip = transform(&matrices[upper], [side * 0.2784, 2.83, 0.70], false);
                let elbow = transform(&matrices[upper], [side * 0.32, 2.1508, 0.5868], false);
                let wrist = transform(&matrices[lower], [side * 0.32, 0.849, 0.74245], false);
                let a: Point = std::array::from_fn(|j| elbow[j] - hip[j]);
                let b: Point = std::array::from_fn(|j| wrist[j] - elbow[j]);
                let dot = (0..3).map(|j| a[j] * b[j]).sum::<f32>();
                let norm = a.iter().map(|x| x * x).sum::<f32>().sqrt()
                    * b.iter().map(|x| x * x).sum::<f32>().sqrt();
                assert!(
                    (dot / norm).clamp(-1., 1.).acos() < 0.35,
                    "foreleg folds at rest"
                );
            }
        }
    }

    #[test]
    fn lion_skin_stays_connected_through_all_actions_and_detail_levels() {
        fn distance(a: Point, b: Point) -> f32 {
            (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
        }
        let lion = get("lion");
        for (detail, mesh) in lion.lods.iter().enumerate() {
            let mut matrices = [IDENTITY; MAX_BONES];
            for (name, clip) in &lion.clips {
                let count = clip.frames.len();
                let intervals = if clip.looping { count } else { count - 1 };
                for frame in 0..count {
                    lion.sample(name, frame as f32 / intervals as f32, &mut matrices);
                    let pose: Vec<_> = mesh
                        .vertices
                        .iter()
                        .map(|v| deform(v, &matrices).0)
                        .collect();
                    for triangle in mesh.indices.chunks_exact(3) {
                        for i in 0..3 {
                            let (a, b) = (triangle[i] as usize, triangle[(i + 1) % 3] as usize);
                            let rest =
                                distance(mesh.vertices[a].position, mesh.vertices[b].position);
                            let posed = distance(pose[a], pose[b]);
                            // Allow coarse edges across flexing joints. Flag the much
                            // larger spikes caused by attachment to an unrelated limb.
                            assert!(
                                posed < (rest + 0.50).max(2.8 * rest),
                                "{name} frame {frame} LOD {detail}: edge {rest:.3} → {posed:.3} m",
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn male_manes_follow_run_and_jump_without_moving_the_face() {
        for name in ["lion", "lion_king"] {
            let model = get(name);
            assert_eq!(model.bones, 30);
            let mesh = model.mesh(2);
            let mane: Vec<_> = mesh
                .vertices
                .iter()
                .filter(|v| {
                    v.bones
                        .iter()
                        .zip(v.weights)
                        .any(|(&b, w)| LION_MANE_BONES.contains(&(b as usize)) && w > 0)
                })
                .collect();
            assert!(mane.len() > 500);
            for v in &mane {
                assert!(
                    !(v.position[2] > 1.22 * 1.32 && v.position[1] > 1.19 * 1.32),
                    "the face must remain independent from the mane"
                );
            }
            for clip in ["run", "air", "land"] {
                let mut peak = 0f32;
                for frame in 0..=40 {
                    let mut pose = [IDENTITY; MAX_BONES];
                    model.sample(clip, frame as f32 / 40., &mut pose);
                    let mut still_mane = pose;
                    for bone in LION_MANE_BONES {
                        still_mane[bone] = pose[3];
                    }
                    for v in &mane {
                        let moving = deform(v, &pose).0;
                        let still = deform(v, &still_mane).0;
                        let d = (0..3)
                            .map(|i| (moving[i] - still[i]).powi(2))
                            .sum::<f32>()
                            .sqrt();
                        peak = peak.max(d);
                    }
                }
                assert!(
                    (0.002..0.04).contains(&peak),
                    "{name} {clip}: mane displacement {peak}"
                );
            }
        }
    }

    #[test]
    fn lion_jump_clips_join_continuously_and_dodges_keep_low_paws() {
        let lion = get("lion");
        for (outgoing, incoming) in [("prepare", "air"), ("air", "land")] {
            let mut end = [IDENTITY; MAX_BONES];
            let mut start = end;
            lion.sample(outgoing, 1., &mut end);
            lion.sample(incoming, 0., &mut start);
            for vertex in &lion.mesh(2).vertices {
                let a = deform(vertex, &end).0;
                let b = deform(vertex, &start).0;
                assert!(
                    (0..3).all(|i| (a[i] - b[i]).abs() < 0.001),
                    "{outgoing} -> {incoming}: {a:?} -> {b:?}"
                );
            }
        }
        for clip in ["dodge_left", "dodge_right", "dodge_back", "dodge_forward"] {
            for frame in 0..=24 {
                let mut pose = [IDENTITY; MAX_BONES];
                lion.sample(clip, frame as f32 / 24., &mut pose);
                let paws: Vec<_> = lion
                    .mesh(2)
                    .vertices
                    .iter()
                    .filter(|v| v.position[1] < 0.16 && v.position[0].abs() > 0.1)
                    .map(|v| deform(v, &pose).0[1])
                    .collect();
                let low = paws.iter().copied().fold(f32::INFINITY, f32::min);
                let high = paws.iter().copied().fold(f32::NEG_INFINITY, f32::max);
                assert!(low > -0.09 && high < 0.48, "{clip} {frame}: {low}..{high}");
            }
        }
    }

    #[test]
    fn male_lion_jump_pushes_from_hind_paws_and_lands_on_fore_paws() {
        for name in ["lion", "lion_king"] {
            let model = get(name);
            let heights = |clip, phase| {
                let mut pose = [IDENTITY; MAX_BONES];
                model.sample(clip, phase, &mut pose);
                let mut low = [f32::INFINITY; 2];
                for vertex in &model.mesh(2).vertices {
                    if vertex.position[1] < 0.16 && vertex.position[0].abs() > 0.1 {
                        let pair = usize::from(vertex.position[2] < 0.);
                        low[pair] = low[pair].min(deform(vertex, &pose).0[1]);
                    }
                }
                low
            };
            let [front, hind] = heights("prepare", 1.);
            assert!(
                hind.abs() < 0.03 && front - hind > 0.3,
                "{name}: rear paws must finish the push while front paws rise"
            );
            let [front, hind] = heights("air", 0.85);
            assert!(
                hind - front > 0.4,
                "{name}: front paws must reach below the tucked rear paws on descent"
            );
            for phase in [0., 0.25] {
                let [front, hind] = heights("land", phase);
                assert!(
                    front.abs() < 0.03 && hind - front > 0.2,
                    "{name}: fore paws must support touchdown before the rear pair"
                );
            }
            for phase in [0.65, 1.] {
                assert!(
                    heights("land", phase).iter().all(|h| h.abs() < 0.03),
                    "{name}: all paws must settle onto the ground after absorption"
                );
            }
        }
    }

    #[test]
    fn feline_paws_plant_and_tuck_without_detached_vertices() {
        for name in ["lion", "lion_king", "lioness"] {
            let model = get(name);
            let mesh = model.mesh(2);
            let mut standing = [IDENTITY; MAX_BONES];
            let mut compressed = [IDENTITY; MAX_BONES];
            model.sample("land", 1., &mut standing);
            model.sample("land", 0.4, &mut compressed);
            let shoulder = mesh
                .vertices
                .iter()
                .filter(|v| v.position[2].abs() < 0.45)
                .max_by(|a, b| a.position[1].total_cmp(&b.position[1]))
                .expect("the shoulder must be modeled");
            assert!(
                deform(shoulder, &compressed).0[1] < deform(shoulder, &standing).0[1] - 0.08,
                "{name}: landing must absorb impact through body compression"
            );
            for (side, front) in [(-1., false), (1., false), (-1., true), (1., true)] {
                let paw: Vec<_> = mesh
                    .vertices
                    .iter()
                    .filter(|v| {
                        v.position[1] < 0.16
                            && v.position[0] * side > 0.1
                            && (v.position[2] > 0.) == front
                    })
                    .collect();
                assert!(!paw.is_empty());
                let mut pose = [IDENTITY; MAX_BONES];
                for action in ["walk", "run", "land"] {
                    for frame in 0..24 {
                        model.sample(action, frame as f32 / 24., &mut pose);
                        let low = paw
                            .iter()
                            .map(|v| deform(v, &pose).0[1])
                            .fold(f32::INFINITY, f32::min);
                        assert!(low > -0.09 && low < 0.68, "{name} {action} {frame}: {low}");
                    }
                }
                model.sample("air", 0.5, &mut pose);
                assert!(
                    paw.iter().all(|v| deform(v, &pose).0[1] > 0.42),
                    "{name} must tuck every paw vertex"
                );
            }
        }
    }
}
