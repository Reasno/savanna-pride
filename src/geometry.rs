//! Original low-poly meshes, with directional face lighting baked into colors.
use raylib_sys as r;
use std::f32::consts::{PI, TAU};

pub type P = [f32; 3];
pub fn add(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: P, t: f32) -> P {
    [a[0] * t, a[1] * t, a[2] * t]
}
fn cross(a: P, b: P) -> P {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(a: P) -> P {
    mul(
        a,
        1. / (a[0] * a[0] + a[1] * a[1] + a[2] * a[2])
            .sqrt()
            .max(0.00001),
    )
}
pub fn rgb(c: u32) -> r::Color {
    rgba(c, 255)
}
pub fn rgba(c: u32, a: u8) -> r::Color {
    r::Color {
        r: (c >> 16) as u8,
        g: (c >> 8) as u8,
        b: c as u8,
        a,
    }
}
pub fn blend(a: u32, b: u32, t: f32) -> u32 {
    [16, 8, 0].into_iter().fold(0, |out, s| {
        let x = ((a >> s) & 255) as f32;
        let y = ((b >> s) & 255) as f32;
        out | ((x + (y - x) * t.clamp(0., 1.)) as u32) << s
    })
}
pub fn v(p: P) -> r::Vector3 {
    r::Vector3 {
        x: p[0],
        y: p[1],
        z: p[2],
    }
}
#[derive(Clone, Copy)]
pub struct Transform {
    pub pos: P,
    pub scale: f32,
    rotation: (f32, f32),
}
impl Default for Transform {
    fn default() -> Self {
        Self {
            pos: [0.; 3],
            scale: 1.,
            rotation: (0., 1.),
        }
    }
}
impl Transform {
    pub fn new(pos: P, yaw: f32, scale: f32) -> Self {
        Self {
            pos,
            scale,
            rotation: yaw.sin_cos(),
        }
    }
    fn point(self, p: P) -> P {
        let (s, c) = self.rotation;
        add(
            self.pos,
            [
                (p[0] * c + p[2] * s) * self.scale,
                p[1] * self.scale,
                (p[2] * c - p[0] * s) * self.scale,
            ],
        )
    }
}
#[derive(Default)]
pub struct Geometry {
    pub vertices: Vec<f32>,
    pub colors: Vec<u8>,
    pub transform: Transform,
}
impl Geometry {
    pub fn clear(&mut self) {
        self.vertices.clear();
        self.colors.clear();
        self.transform = Transform::default();
    }
    pub fn tri(&mut self, a: P, b: P, c: P, color: u32) {
        let a = self.transform.point(a);
        let b = self.transform.point(b);
        let c = self.transform.point(c);
        let normal = unit(cross(sub(b, a), sub(c, a)));
        let light = (normal[0] * -0.42 + normal[1] * 0.82 + normal[2] * 0.37).max(0.);
        let shade = 0.69 + 0.31 * light;
        let base = rgb(color);
        let color = [
            (base.r as f32 * shade) as u8,
            (base.g as f32 * shade) as u8,
            (base.b as f32 * shade) as u8,
            255,
        ];
        for p in [a, b, c] {
            self.vertices.extend(p);
            self.colors.extend(color);
        }
    }
    pub fn quad(&mut self, a: P, b: P, c: P, d: P, color: u32) {
        self.tri(a, b, c, color);
        self.tri(a, c, d, color);
    }
    pub fn painted_quad(&mut self, points: [P; 4], colors: [u32; 4]) {
        for face in [[0, 1, 2], [0, 2, 3]] {
            self.painted_tri(face.map(|i| points[i]), face.map(|i| colors[i]));
        }
    }
    pub fn painted_tri(&mut self, [a, b, c]: [P; 3], colors: [u32; 3]) {
        let normal = unit(cross(sub(b, a), sub(c, a)));
        let shade = 0.69 + 0.31 * (-0.42 * normal[0] + 0.82 * normal[1] + 0.37 * normal[2]).max(0.);
        self.colored_tri(
            [a, b, c],
            colors.map(|c| {
                let c = rgb(c);
                [
                    (c.r as f32 * shade) as u8,
                    (c.g as f32 * shade) as u8,
                    (c.b as f32 * shade) as u8,
                    255,
                ]
            }),
        );
    }
    pub fn colored_tri(&mut self, points: [P; 3], colors: [[u8; 4]; 3]) {
        for (point, color) in points.into_iter().zip(colors) {
            self.vertices.extend(point);
            self.colors.extend(color);
        }
    }
    pub fn translucent_quad(&mut self, points: [P; 4], color: [u8; 3], alpha: [u8; 4]) {
        for i in [0, 1, 2, 0, 2, 3] {
            self.vertices.extend(points[i]);
            self.colors.extend([color[0], color[1], color[2], alpha[i]]);
        }
    }
    pub fn grass_blade(&mut self, points: [P; 3], color: u32) {
        let c = rgb(color);
        for (p, alpha) in points.into_iter().zip([178, 178, 14]) {
            self.vertices.extend(self.transform.point(p));
            self.colors.extend([c.r, c.g, c.b, alpha]);
        }
    }
    /// Vertex normals keep broad skin surfaces smooth at handheld mesh budgets.
    pub fn smooth_tri(&mut self, points: [P; 3], normals: [P; 3], color: u32) {
        self.shaded_tri(points, normals, [color; 3]);
    }
    pub fn shaded_tri(&mut self, points: [P; 3], normals: [P; 3], colors: [u32; 3]) {
        let (s, c) = self.transform.rotation;
        for ((point, normal), color) in points.into_iter().zip(normals).zip(colors) {
            let base = rgb(color);
            let normal = unit(normal);
            let nx = normal[0] * c + normal[2] * s;
            let nz = normal[2] * c - normal[0] * s;
            let light = (-0.42 * nx + 0.82 * normal[1] + 0.37 * nz).max(0.);
            let shade = 0.69 + 0.31 * light;
            self.vertices.extend(self.transform.point(point));
            self.colors.extend([
                (base.r as f32 * shade) as u8,
                (base.g as f32 * shade) as u8,
                (base.b as f32 * shade) as u8,
                255,
            ]);
        }
    }
    pub fn ellipsoid(&mut self, p: P, scale: P, color: u32, rings: usize, slices: usize) {
        self.ellipsoid_surface(p, scale, color, rings, slices, false);
    }
    /// 连续法线让远山和动物曲面保持平滑的明暗。
    pub fn smooth_ellipsoid(&mut self, p: P, scale: P, color: u32, rings: usize, slices: usize) {
        self.ellipsoid_surface(p, scale, color, rings, slices, true);
    }
    fn ellipsoid_surface(
        &mut self,
        p: P,
        scale: P,
        color: u32,
        rings: usize,
        slices: usize,
        smooth: bool,
    ) {
        // Reuse the angular samples across adjacent faces. Primitive sizes
        // are small; all current models fit these stack arrays.
        assert!((1..=16).contains(&rings) && (3..=24).contains(&slices));
        let mut longitudes = [(0., 0.); 25];
        for (i, v) in longitudes[..=slices].iter_mut().enumerate() {
            *v = (TAU * i as f32 / slices as f32).sin_cos();
        }
        let latitude = |j: usize| {
            let lat = -PI / 2. + PI * j as f32 / rings as f32;
            lat.sin_cos()
        };
        let point = |(lat_sin, lat_cos), (lon_sin, lon_cos)| {
            add(
                p,
                [
                    lat_cos * lon_sin * scale[0],
                    lat_sin * scale[1],
                    lat_cos * lon_cos * scale[2],
                ],
            )
        };
        let mut lower = latitude(0);
        for j in 0..rings {
            let upper = latitude(j + 1);
            let mut a = point(lower, longitudes[0]);
            let mut b = point(upper, longitudes[0]);
            for &lon in &longitudes[1..=slices] {
                let c = point(upper, lon);
                let d = point(lower, lon);
                if smooth {
                    let normal =
                        |v: P| std::array::from_fn(|i| (v[i] - p[i]) / (scale[i] * scale[i]));
                    self.smooth_tri([a, d, c], [normal(a), normal(d), normal(c)], color);
                    self.smooth_tri([a, c, b], [normal(a), normal(c), normal(b)], color);
                } else {
                    self.quad(a, d, c, b, color);
                }
                a = d;
                b = c;
            }
            lower = upper;
        }
    }
    pub fn blob(&mut self, p: P, scale: P, c: u32) {
        self.ellipsoid(p, scale, c, 4, 7);
    }
    /// One weathered solid, with shared edges between its base and crown.
    pub fn rock(&mut self, half: [f32; 2], top: f32, tint: f32, color: u32) {
        self.rock_surface(half, top, tint, color, false);
    }
    pub fn painted_rock(&mut self, half: [f32; 2], top: f32, tint: f32, color: u32) {
        self.rock_surface(half, top, tint, color, true);
    }
    fn rock_surface(&mut self, half: [f32; 2], top: f32, tint: f32, color: u32, painted: bool) {
        let mut rings = [[[0.; 3]; 8]; 3];
        for i in 0..8 {
            let (s, c) = (i as f32 * TAU / 8.).sin_cos();
            let facet = (i as f32 * 2.7 + tint * 5.).sin();
            let x = s * half[0] * (0.96 + facet * 0.04);
            let z = c * half[1] * (0.96 + facet * 0.04);
            rings[0][i] = [x * 0.75, -0.32, z * 0.75];
            rings[1][i] = [x, top * (0.22 + facet * 0.07), z];
            rings[2][i] = [
                x * 0.54 - half[0] * 0.10,
                top * (0.88 + facet * 0.12),
                z * 0.58 + half[1] * 0.08,
            ];
        }
        for i in 0..8 {
            let j = (i + 1) % 8;
            self.quad(rings[0][i], rings[0][j], rings[1][j], rings[1][i], color);
            let [a, b, c, d] = [rings[1][i], rings[1][j], rings[2][j], rings[2][i]];
            self.tri(a, b, c, color);
            if painted && (i == 0 || i == 7) {
                self.pigmented_face([a, c, d], color);
            } else {
                self.tri(a, c, d, color);
            }
            self.tri(
                [-half[0] * 0.12, top * 0.96, half[1] * 0.08],
                rings[2][i],
                rings[2][j],
                blend(color, 0xe3cba0, 0.12),
            );
        }
    }
    fn pigmented_face(&mut self, [a, b, c]: [P; 3], stone: u32) {
        // Vertex color puts the ochre in the rock itself. The face has no
        // second layer and the pigment fades before the shared rock edges.
        const STEPS: usize = 8;
        let along = sub(b, a);
        let up = sub(c, a);
        let normal = cross(along, up);
        let sample = |i: usize, j: usize| {
            let u = i as f32 / STEPS as f32;
            let v = j as f32 / STEPS as f32;
            let point = add(a, add(mul(along, u), mul(up, v)));
            let edge = (8. * u.min(v).min(1. - u - v)).clamp(0., 1.);
            let stripe = v - 0.22 * u;
            let gap = (stripe - 0.19).abs().min((stripe - 0.40).abs());
            let paint = (1. - gap / 0.105).clamp(0., 1.) * edge;
            (point, blend(stone, 0x8f3d29, 0.9 * paint))
        };
        for i in 0..STEPS {
            for j in 0..STEPS - i {
                let (p, cp) = sample(i, j);
                let (q, cq) = sample(i + 1, j);
                let (r, cr) = sample(i, j + 1);
                self.shaded_tri([p, q, r], [normal; 3], [cp, cq, cr]);
                if i + j + 2 <= STEPS {
                    let (s, cs) = sample(i + 1, j + 1);
                    self.shaded_tri([q, s, r], [normal; 3], [cq, cs, cr]);
                }
            }
        }
    }
    pub fn beam(&mut self, a: P, b: P, ra: f32, rb: f32, color: u32, sides: usize) {
        let axis = unit(sub(b, a));
        let right = unit(cross(
            axis,
            if axis[1].abs() < 0.9 {
                [0., 1., 0.]
            } else {
                [1., 0., 0.]
            },
        ));
        let up = cross(axis, right);
        let ring = |p: P, r: f32, i: usize| {
            let theta = TAU * i as f32 / sides as f32;
            add(
                p,
                add(mul(right, theta.cos() * r), mul(up, theta.sin() * r)),
            )
        };
        for i in 0..sides {
            let p = ring(a, ra, i);
            let q = ring(a, ra, i + 1);
            let s = ring(b, rb, i + 1);
            let t = ring(b, rb, i);
            self.quad(p, q, s, t, color);
            self.tri(a, q, p, color);
            self.tri(b, t, s, color);
        }
    }
    pub fn ring(&mut self, p: P, radius: f32, width: f32, color: u32) {
        for i in 0..32 {
            let a = i as f32 * TAU / 32.;
            let b = (i + 1) as f32 * TAU / 32.;
            self.quad(
                add(p, [a.sin() * radius, 0., a.cos() * radius]),
                add(
                    p,
                    [a.sin() * (radius + width), 0., a.cos() * (radius + width)],
                ),
                add(
                    p,
                    [b.sin() * (radius + width), 0., b.cos() * (radius + width)],
                ),
                add(p, [b.sin() * radius, 0., b.cos() * radius]),
                color,
            );
        }
    }
    pub fn ground_ring(&mut self, p: savanna_pride::math::V2, radius: f32, width: f32, color: u32) {
        let start = self.vertices.len();
        self.ring([p.x, 0., p.z], radius.max(0.05), width, color);
        for vertex in self.vertices[start..].chunks_exact_mut(3) {
            vertex[1] =
                savanna_pride::world::height(savanna_pride::math::V2::new(vertex[0], vertex[2]))
                    + 0.11;
        }
    }
    pub fn draw(&self) {
        unsafe {
            r::rlSetTexture(0);
            r::rlBegin(4);
            for (p, c) in self
                .vertices
                .chunks_exact(3)
                .zip(self.colors.chunks_exact(4))
            {
                r::rlColor4ub(c[0], c[1], c[2], c[3]);
                r::rlVertex3f(p[0], p[1], p[2]);
            }
            r::rlEnd();
        }
    }
    pub fn upload(&self) -> r::Mesh {
        self.upload_with_usage(false)
    }
    fn upload_dynamic(&self) -> r::Mesh {
        self.upload_with_usage(true)
    }
    fn upload_with_usage(&self, dynamic: bool) -> r::Mesh {
        unsafe fn buffer<T: Copy>(data: &[T]) -> *mut T {
            unsafe {
                let ptr = r::MemAlloc(std::mem::size_of_val(data) as u32).cast::<T>();
                std::ptr::copy_nonoverlapping(data.as_ptr(), ptr, data.len());
                ptr
            }
        }
        unsafe {
            let mut m: r::Mesh = std::mem::zeroed();
            m.vertexCount = (self.vertices.len() / 3) as i32;
            m.triangleCount = m.vertexCount / 3;
            m.vertices = buffer(&self.vertices);
            m.colors = buffer(&self.colors);
            let uv: Vec<f32> = self
                .vertices
                .chunks_exact(3)
                .flat_map(|p| [p[0] / 12., p[2] / 12.])
                .collect();
            m.texcoords = buffer(&uv);
            r::UploadMesh(&mut m, dynamic);
            m
        }
    }
}

/// Two bulk VBO updates per frame keep animated geometry off the rlgl immediate path.
pub struct DynamicMesh {
    mesh: r::Mesh,
    capacity: usize,
}
impl Default for DynamicMesh {
    fn default() -> Self {
        Self {
            mesh: unsafe { std::mem::zeroed() },
            capacity: 0,
        }
    }
}
impl DynamicMesh {
    pub fn draw(&mut self, geometry: &Geometry, material: r::Material) {
        let count = geometry.vertices.len() / 3;
        if count == 0 {
            return;
        }
        unsafe {
            if count > self.capacity {
                if self.capacity > 0 {
                    r::UnloadMesh(self.mesh);
                }
                self.capacity = (count / 12288 + 1) * 12288;
                let mut storage = Geometry::default();
                storage.vertices.resize(self.capacity * 3, 0.);
                storage.colors.resize(self.capacity * 4, 255);
                self.mesh = storage.upload_dynamic();
            }
            r::UpdateMeshBuffer(
                self.mesh,
                0,
                geometry.vertices.as_ptr().cast(),
                (geometry.vertices.len() * 4) as i32,
                0,
            );
            r::UpdateMeshBuffer(
                self.mesh,
                3,
                geometry.colors.as_ptr().cast(),
                geometry.colors.len() as i32,
                0,
            );
            self.mesh.vertexCount = count as i32;
            self.mesh.triangleCount = count as i32 / 3;
            r::DrawMesh(
                self.mesh,
                material,
                r::Matrix {
                    m0: 1.,
                    m5: 1.,
                    m10: 1.,
                    m15: 1.,
                    ..std::mem::zeroed()
                },
            );
        }
    }
}
impl Drop for DynamicMesh {
    fn drop(&mut self) {
        if self.capacity > 0 {
            unsafe {
                r::UnloadMesh(self.mesh);
            }
        }
    }
}

/// Submit world-space meshes with one shader and camera for the whole pass.
/// Materials in this pass use only diffuse color and texture slot zero.
pub struct MeshPass {
    shader: r::Shader,
    texture: Option<u32>,
    color: Option<[u8; 4]>,
    bound: bool,
}
impl MeshPass {
    pub fn new(shader: r::Shader) -> Self {
        unsafe {
            r::rlDrawRenderBatchActive();
            r::rlEnableShader(shader.id);
            let loc = |index: r::ShaderLocationIndex| *shader.locs.add(index as usize);
            let view = r::rlGetMatrixModelview();
            let projection = r::rlGetMatrixProjection();
            let model = r::rlGetMatrixTransform();
            let model_view = r::MatrixMultiply(model, view);
            r::rlSetUniformMatrix(
                loc(r::ShaderLocationIndex::SHADER_LOC_MATRIX_MVP),
                r::MatrixMultiply(model_view, projection),
            );
            for (index, matrix) in [
                (r::ShaderLocationIndex::SHADER_LOC_MATRIX_VIEW, view),
                (
                    r::ShaderLocationIndex::SHADER_LOC_MATRIX_PROJECTION,
                    projection,
                ),
                (r::ShaderLocationIndex::SHADER_LOC_MATRIX_MODEL, model),
                (
                    r::ShaderLocationIndex::SHADER_LOC_MATRIX_NORMAL,
                    r::MatrixTranspose(r::MatrixInvert(model)),
                ),
            ] {
                let location = loc(index);
                if location >= 0 {
                    r::rlSetUniformMatrix(location, matrix);
                }
            }
            r::rlActiveTextureSlot(0);
            r::rlSetUniform(
                loc(r::ShaderLocationIndex::SHADER_LOC_MAP_ALBEDO),
                (&0i32 as *const i32).cast(),
                r::ShaderUniformDataType::SHADER_UNIFORM_INT as i32,
                1,
            );
        }
        Self {
            shader,
            texture: None,
            color: None,
            bound: true,
        }
    }
    pub fn draw(&mut self, mesh: r::Mesh, material: r::Material) {
        unsafe {
            if !self.bound {
                r::rlEnableShader(self.shader.id);
                self.bound = true;
            }
            if mesh.vaoId == 0 || !r::rlEnableVertexArray(mesh.vaoId) {
                r::DrawMesh(mesh, material, r::MatrixIdentity());
                self.bound = false;
                self.texture = None;
                self.color = None;
                return;
            }
            let diffuse = &*material.maps;
            if self.texture != Some(diffuse.texture.id) {
                r::rlActiveTextureSlot(0);
                r::rlEnableTexture(diffuse.texture.id);
                self.texture = Some(diffuse.texture.id);
            }
            let c = diffuse.color;
            let color = [c.r, c.g, c.b, c.a];
            if self.color != Some(color) {
                let values = color.map(|v| v as f32 / 255.);
                r::rlSetUniform(
                    *self
                        .shader
                        .locs
                        .add(r::ShaderLocationIndex::SHADER_LOC_COLOR_DIFFUSE as usize),
                    values.as_ptr().cast(),
                    r::ShaderUniformDataType::SHADER_UNIFORM_VEC4 as i32,
                    1,
                );
                self.color = Some(color);
            }
            if mesh.indices.is_null() {
                r::rlDrawVertexArray(0, mesh.vertexCount);
            } else {
                r::rlDrawVertexArrayElements(0, mesh.triangleCount * 3, std::ptr::null());
            }
        }
    }
}
impl Drop for MeshPass {
    fn drop(&mut self) {
        unsafe {
            r::rlActiveTextureSlot(0);
            r::rlDisableTexture();
            r::rlDisableVertexArray();
            r::rlDisableVertexBuffer();
            r::rlDisableVertexBufferElement();
            r::rlDisableShader();
        }
    }
}

/// Keep the active batch at a stable address until all drawing resources are gone.
pub struct RenderBatch(Option<Box<r::rlRenderBatch>>);
impl RenderBatch {
    pub fn new() -> Self {
        let batch = if cfg!(feature = "gizlet-os") {
            let mut batch = Box::new(unsafe { r::rlLoadRenderBatch(24, 4096) });
            unsafe { r::rlSetRenderBatchActive(&mut *batch) };
            Some(batch)
        } else {
            None
        };
        Self(batch)
    }
}
impl Drop for RenderBatch {
    fn drop(&mut self) {
        if let Some(batch) = self.0.take() {
            unsafe {
                r::rlSetRenderBatchActive(std::ptr::null_mut());
                r::rlUnloadRenderBatch(*batch);
            }
        }
    }
}
