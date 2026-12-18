//! Mesh submission, transforms and gameplay effect geometry.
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
    pub fn point(self, p: P) -> P {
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
    pub fn normal(self, p: P) -> P {
        let (s, c) = self.rotation;
        unit([p[0] * c + p[2] * s, p[1], p[2] * c - p[0] * s])
    }
}
#[derive(Default)]
pub struct Geometry {
    pub vertices: Vec<f32>,
    pub colors: Vec<u8>,
    pub texcoords: Vec<f32>,
    pub transform: Transform,
    indices: Vec<u16>,
    sections: Vec<(usize, usize)>,
    indexed: bool,
    pub(crate) actors: Option<crate::model_render::ActorBatch>,
}
impl Geometry {
    pub fn indexed() -> Self {
        Self {
            indexed: true,
            ..Self::default()
        }
    }
    /// Indices are local to a section since raylib's element type is u16.
    pub fn elements(&mut self, count: usize, elements: impl IntoIterator<Item = u32>) -> bool {
        if !self.indexed {
            return false;
        }
        assert!(count <= 1 << 16);
        let vertices = self.vertices.len() / 3;
        let start = match self.sections.last() {
            Some(&(start, _)) if vertices - start + count <= 1 << 16 => start,
            _ => {
                self.sections.push((vertices, self.indices.len()));
                vertices
            }
        };
        let base = (vertices - start) as u32;
        self.indices
            .extend(elements.into_iter().map(|i| (base + i) as u16));
        true
    }
    pub fn clear(&mut self) {
        self.vertices.clear();
        self.colors.clear();
        self.texcoords.clear();
        self.indices.clear();
        self.sections.clear();
        if let Some(actors) = &mut self.actors {
            actors.clear();
        }
        self.transform = Transform::default();
    }
    pub fn tri(&mut self, a: P, b: P, c: P, color: u32) {
        self.pad_uv();
        self.elements(3, 0..3);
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
            self.texcoords.extend([0.001, 0.001]);
        }
    }
    pub fn quad(&mut self, a: P, b: P, c: P, d: P, color: u32) {
        self.tri(a, b, c, color);
        self.tri(a, c, d, color);
    }
    pub fn translucent_quad(&mut self, points: [P; 4], color: [u8; 3], alpha: [u8; 4]) {
        self.pad_uv();
        let logical = [0, 1, 2, 0, 2, 3];
        let indexed = self.elements(4, logical.map(|i| i as u32));
        let unique = [0, 1, 2, 3];
        for &i in if indexed { &unique[..] } else { &logical[..] } {
            self.vertices.extend(points[i]);
            self.colors.extend([color[0], color[1], color[2], alpha[i]]);
            self.texcoords.extend([0.001, 0.001]);
        }
    }
    pub fn ellipsoid(&mut self, p: P, scale: P, color: u32, rings: usize, slices: usize) {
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
                self.quad(a, d, c, b, color);
                a = d;
                b = c;
            }
            lower = upper;
        }
    }
    pub fn blob(&mut self, p: P, scale: P, c: u32) {
        self.ellipsoid(p, scale, c, 4, 7);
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
    pub fn pad_uv(&mut self) {
        self.texcoords.resize(self.vertices.len() / 3 * 2, 0.001);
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
            let count = self.vertices.len() / 3;
            let mut uv = self.texcoords.clone();
            uv.resize(count * 2, 0.001);
            let mut unique = std::collections::HashMap::new();
            let mut points = Vec::new();
            let mut colors = Vec::new();
            let mut texcoords = Vec::new();
            let mut indices = Vec::new();
            if !self.indices.is_empty() {
                assert_eq!(self.sections.len(), 1);
                m.indices = buffer(&self.indices);
                m.vertexCount = count as i32;
                m.vertices = buffer(&self.vertices);
                m.colors = buffer(&self.colors);
                m.texcoords = buffer(&uv);
                m.triangleCount = self.indices.len() as i32 / 3;
            } else if !dynamic && count <= u16::MAX as usize {
                for i in 0..count {
                    let p: [u32; 3] = std::array::from_fn(|j| self.vertices[i * 3 + j].to_bits());
                    let c: [u8; 4] = self.colors[i * 4..i * 4 + 4].try_into().unwrap();
                    let t = [uv[i * 2].to_bits(), uv[i * 2 + 1].to_bits()];
                    let next = unique.len() as u16;
                    let index = *unique.entry((p, c, t)).or_insert_with(|| {
                        points.extend_from_slice(&self.vertices[i * 3..i * 3 + 3]);
                        colors.extend(c);
                        texcoords.extend_from_slice(&uv[i * 2..i * 2 + 2]);
                        next
                    });
                    indices.push(index);
                }
                m.indices = buffer(&indices);
                m.vertexCount = unique.len() as i32;
                m.vertices = buffer(&points);
                m.colors = buffer(&colors);
                m.texcoords = buffer(&texcoords);
            } else {
                m.vertexCount = count as i32;
                m.vertices = buffer(&self.vertices);
                m.colors = buffer(&self.colors);
                m.texcoords = buffer(&uv);
            }
            if self.indices.is_empty() {
                m.triangleCount = count as i32 / 3;
            }
            r::UploadMesh(&mut m, dynamic);
            m
        }
    }
}

/// Four slots keep CPU skinning uploads away from in-flight Panfrost reads.
pub struct DynamicMesh {
    rings: Vec<MeshRing>,
    slots: usize,
}
struct MeshRing {
    meshes: [r::Mesh; 4],
    slot: usize,
    capacity: usize,
    index_capacity: usize,
}
impl Default for DynamicMesh {
    fn default() -> Self {
        Self {
            rings: Vec::new(),
            slots: mesh_slots(),
        }
    }
}
pub(crate) fn mesh_slots() -> usize {
    if std::env::var("SAVANNA_MESH_BUFFERS").is_ok_and(|v| v == "1") {
        1
    } else {
        4
    }
}
impl DynamicMesh {
    pub fn draw(&mut self, geometry: &Geometry, material: r::Material) {
        let count = geometry.vertices.len() / 3;
        if count == 0 {
            return;
        }
        let n = geometry.sections.len().max(1);
        self.rings
            .resize_with(n.max(self.rings.len()), || MeshRing {
                meshes: unsafe { std::mem::zeroed() },
                slot: 0,
                capacity: 0,
                index_capacity: 0,
            });
        let mut pass = MeshPass::new(material.shader);
        for j in 0..n {
            let (v0, i0) = geometry.sections.get(j).copied().unwrap_or((0, 0));
            let (v1, i1) = geometry
                .sections
                .get(j + 1)
                .copied()
                .unwrap_or((count, geometry.indices.len()));
            self.rings[j].draw(
                self.slots,
                &mut pass,
                material,
                &geometry.vertices[v0 * 3..v1 * 3],
                &geometry.colors[v0 * 4..v1 * 4],
                &geometry.texcoords[v0 * 2..v1 * 2],
                &geometry.indices[i0..i1],
            );
        }
    }
}
impl MeshRing {
    fn draw(
        &mut self,
        slots: usize,
        pass: &mut MeshPass,
        material: r::Material,
        positions: &[f32],
        colors: &[u8],
        texcoords: &[f32],
        indices: &[u16],
    ) {
        let count = positions.len() / 3;
        unsafe {
            if count > self.capacity || indices.len() > self.index_capacity {
                for mesh in &mut self.meshes[..slots] {
                    if !mesh.vboId.is_null() {
                        r::UnloadMesh(*mesh);
                    }
                }
                self.capacity = self.capacity.max(count.next_multiple_of(4096));
                self.index_capacity = self
                    .index_capacity
                    .max(indices.len().next_multiple_of(12288));
                let mut storage = Geometry::default();
                storage.vertices.resize(self.capacity * 3, 0.);
                storage.colors.resize(self.capacity * 4, 255);
                if self.index_capacity > 0 {
                    storage.indices.resize(self.index_capacity, 0);
                    storage.sections.push((0, 0));
                }
                for mesh in &mut self.meshes[..slots] {
                    *mesh = storage.upload_dynamic();
                }
            }
            let slot = self.slot;
            self.slot = (self.slot + 1) % slots;
            let mesh = &mut self.meshes[slot];
            r::UpdateMeshBuffer(
                *mesh,
                0,
                positions.as_ptr().cast(),
                std::mem::size_of_val(positions) as i32,
                0,
            );
            r::UpdateMeshBuffer(*mesh, 3, colors.as_ptr().cast(), colors.len() as i32, 0);
            if !texcoords.is_empty() {
                r::UpdateMeshBuffer(
                    *mesh,
                    1,
                    texcoords.as_ptr().cast(),
                    std::mem::size_of_val(texcoords) as i32,
                    0,
                );
            }
            if !indices.is_empty() {
                // WebGL requires a buffer to keep its original binding type.
                // Bind the owner VAO so another mesh keeps its own element buffer.
                r::rlEnableVertexArray(mesh.vaoId);
                r::rlUpdateVertexBufferElements(
                    *mesh.vboId.add(6),
                    indices.as_ptr().cast(),
                    std::mem::size_of_val(indices) as i32,
                    0,
                );
            }
            mesh.vertexCount = count as i32;
            mesh.triangleCount = (if indices.is_empty() {
                count
            } else {
                indices.len()
            }) as i32
                / 3;
            pass.draw(*mesh, material);
        }
    }
}
impl Drop for MeshRing {
    fn drop(&mut self) {
        if self.capacity > 0 {
            unsafe {
                for mesh in self.meshes {
                    if !mesh.vboId.is_null() {
                        r::UnloadMesh(mesh);
                    }
                }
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
            self.bind_material(material);
            if mesh.indices.is_null() {
                r::rlDrawVertexArray(0, mesh.vertexCount);
            } else {
                r::rlDrawVertexArrayElements(0, mesh.triangleCount * 3, std::ptr::null());
            }
        }
    }
    pub(crate) fn bind_material(&mut self, material: r::Material) {
        unsafe {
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
