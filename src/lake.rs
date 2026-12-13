//! The waterhole and its bank occupy disjoint parts of the same terrain cells.
use crate::geometry::{Geometry, P, blend, rgba};
use savanna_pride::{
    content::WATER,
    math::V2,
    world::{SPRING_WATER_LEVEL, spring_distance},
};

const LEVEL: f32 = -0.72;
const BANK_SHADE: u32 = 0x849881;

pub fn cell_level(corners: [V2; 4]) -> Option<f32> {
    // The outer row is above the water on all sides. Other valleys are dry.
    if corners.into_iter().any(|p| {
        let rim = p - WATER;
        rim.x.abs().max(rim.z.abs()) <= 10.
    }) {
        Some(LEVEL)
    } else if corners.into_iter().any(|p| spring_distance(p) < 1.05) {
        Some(SPRING_WATER_LEVEL)
    } else {
        None
    }
}

fn crossing(mut a: P, mut b: P, level: f32) -> P {
    // Adjacent faces visit their common edge in opposite directions.
    // Interpolate in the same order to share the exact shoreline vertices.
    if (a[0], a[2]) > (b[0], b[2]) {
        std::mem::swap(&mut a, &mut b);
    }
    let t = (level - a[1]) / (b[1] - a[1]);
    [a[0] + (b[0] - a[0]) * t, level, a[2] + (b[2] - a[2]) * t]
}

fn clip(tri: [P; 3], wet: bool, level: f32) -> ([[f32; 3]; 4], usize) {
    let keep = |p: P| (p[1] < level) == wet;
    let mut polygon = [[0.; 3]; 4];
    let mut len = 0;
    let mut push = |p| {
        if len == 0 || polygon[len - 1] != p {
            polygon[len] = p;
            len += 1;
        }
    };
    for i in 0..3 {
        let (a, b) = (tri[i], tri[(i + 1) % 3]);
        if keep(a) {
            push(a);
        }
        if keep(a) != keep(b) {
            push(crossing(a, b, level));
        }
    }
    if len > 1 && polygon[0] == polygon[len - 1] {
        len -= 1;
    }
    (polygon, len)
}

pub fn bank_and_water(
    ground: &mut Geometry,
    water: &mut Geometry,
    corners: [P; 4],
    level: f32,
    ground_color: impl Fn(V2) -> u32,
) {
    for face in [[0, 1, 2], [0, 2, 3]] {
        let tri = face.map(|i| corners[i]);
        let (dry, n) = clip(tri, false, level);
        for i in 1..n.saturating_sub(1) {
            let tri = [dry[0], dry[i], dry[i + 1]];
            let colors = tri.map(|[x, y, z]| {
                let bank_width = if level == SPRING_WATER_LEVEL {
                    0.28
                } else {
                    0.17
                };
                let shore = (1. - (y - level) / bank_width).clamp(0., 1.);
                blend(ground_color(V2::new(x, z)), BANK_SHADE, 0.7 * shore)
            });
            ground.painted_tri(tri, colors);
        }
        let (wet, n) = clip(tri, true, level);
        for i in 1..n.saturating_sub(1) {
            let tri = [wet[0], wet[i], wet[i + 1]];
            let colors = tri.map(|[_, y, _]| {
                let depth = ((level - y) / 0.40).clamp(0., 1.);
                let color = rgba(blend(BANK_SHADE, 0x488980, depth), (depth * 255.) as u8);
                [color.r, color.g, color.b, color.a]
            });
            water.colored_tri(tri.map(|[x, _, z]| [x, level, z]), colors);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use savanna_pride::{content::SPRING, world::height};

    fn area([a, b, c]: [P; 3]) -> f32 {
        ((b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2])) * 0.5
    }

    #[test]
    fn lake_and_bank_partition_the_real_terrain_without_overlap() {
        for (center, level, min_area, max_area) in [
            (WATER, LEVEL, 50., 120.),
            (SPRING, SPRING_WATER_LEVEL, 35., 85.),
        ] {
            let mut wet_area = 0.;
            let mut edges = 0;
            for z in -15i32..15 {
                for x in -15i32..15 {
                    let a = center + V2::new(x as f32 * 2., z as f32 * 2.);
                    let cell = [
                        a,
                        a + V2::new(0., 2.),
                        a + V2::new(2., 2.),
                        a + V2::new(2., 0.),
                    ];
                    for face in [[0, 1, 2], [0, 2, 3]] {
                        let tri = face.map(|i| [cell[i].x, height(cell[i]), cell[i].z]);
                        if cell_level(cell) != Some(level) {
                            if center == WATER && x.abs() <= 7 && z.abs() <= 7
                                || center == SPRING && cell.iter().any(|p| spring_distance(*p) < 1.)
                            {
                                assert!(tri.iter().all(|p| p[1] >= level), "{tri:?}");
                            }
                            continue;
                        }
                        let mut partition = 0.;
                        for wet in [false, true] {
                            let (p, n) = clip(tri, wet, level);
                            for &v in &p[..n] {
                                assert!((v[1] - height(V2::new(v[0], v[2]))).abs() < 0.00001);
                            }
                            for i in 1..n.saturating_sub(1) {
                                let a = area([p[0], p[i], p[i + 1]]);
                                assert!(a >= 0.);
                                partition += a;
                                if wet {
                                    wet_area += a;
                                }
                            }
                            if wet && n >= 3 && n < 4 {
                                edges += p[..n].iter().filter(|v| v[1] == level).count();
                            }
                        }
                        assert!((partition - area(tri)).abs() < 0.00005);
                        for i in 0..3 {
                            let (a, b) = (tri[i], tri[(i + 1) % 3]);
                            if (a[1] < level) != (b[1] < level) {
                                assert_eq!(crossing(a, b, level), crossing(b, a, level));
                            }
                        }
                    }
                }
            }
            assert!(
                wet_area > min_area && wet_area < max_area && edges > 10,
                "{wet_area} {edges}"
            );
        }
    }
}
