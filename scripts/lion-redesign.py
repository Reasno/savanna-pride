"""Experimental male-lion redesign.

Standalone Blender authoring run. It builds a new lion mesh, fits it to the
shared 26-bone lion skeleton and bakes the existing gait actions, then writes
a preview-only SPM archive. It never edits assets/blender/savanna.blend or
assets/models/savanna.spm.

Usage:
  Blender --background --python scripts/lion-redesign.py -- <root> <out.spm>
"""
import json
import math
import struct
import sys
from pathlib import Path

import bpy
from mathutils import Matrix, Vector

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import quadrupeds as Q  # noqa: E402
from quadrupeds import SPEC, mix, sweep  # noqa: E402
from quadruped_motion import animate  # noqa: E402

ARGS = sys.argv[sys.argv.index("--") + 1:]
ROOT = Path(ARGS[0])
OUT = Path(ARGS[1])
TAU = math.tau

C = Matrix(((1, 0, 0, 0), (0, 0, -1, 0), (0, 1, 0, 0), (0, 0, 0, 1)))
CI = C.inverted()

# Palette: sun-bleached dorsal fur, warm flank, pale belly and mask.
FUR = 0xc08a4e
FUR_DARK = 0xa9723c
FUR_LIGHT = 0xd7a765
BELLY = 0xe9cfa2
CREAM = 0xf2e1c2
MANE = 0x8a5a2c
MANE_TOP = 0xa06f38
MANE_TIP = 0x4c2c15
DARK = 0x2a1a12
AMBER = 0xd9a441


def smooth(t):
    t = max(0.0, min(1.0, t))
    return t * t * (3 - 2 * t)


class Builder:
    """Vertex-colour mesh with two-bone skin weights."""

    def __init__(self):
        self.vertices, self.faces, self.colors, self.weights = [], [], [], []

    def vertex(self, p, color, bone="root", second=None, weight=1.0, alpha=1.0):
        self.vertices.append(Q.xyz(p))
        self.colors.append((((color >> 16) & 255) / 255, ((color >> 8) & 255) / 255,
                            (color & 255) / 255, alpha))
        self.weights.append([(bone, weight)] + ([(second, 1 - weight)] if second else []))
        return len(self.vertices) - 1

    def face(self, *indices):
        self.faces.append(tuple(indices))

    def oval(self, center, size, color, bone="root", rings=4, sides=9, second=None, weight=1.0):
        cx, cy, cz = center
        sx, sy, sz = size
        grid = []
        for j in range(rings + 1):
            v = -math.pi / 2 + math.pi * j / rings
            r = math.cos(v)
            h = math.sin(v)
            ring = []
            for i in range(sides):
                a = TAU * i / sides
                p = (cx + r * math.cos(a) * sx, cy + h * sy, cz + r * math.sin(a) * sz)
                ring.append(self.vertex(p, color, bone, second, weight))
            grid.append(ring)
        for a, b in zip(grid, grid[1:]):
            for i in range(sides):
                n = (i + 1) % sides
                self.face(a[i], a[n], b[n], b[i])
        return grid

    def object(self, name, rig):
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(self.vertices, [], self.faces)
        mesh.update()
        obj = bpy.data.objects.new(name, mesh)
        bpy.context.collection.objects.link(obj)
        bpy.context.view_layer.objects.active = obj
        obj.select_set(True)
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.mesh.normals_make_consistent(inside=False)
        bpy.ops.object.mode_set(mode="OBJECT")
        color = mesh.color_attributes.new(name="Color", type="BYTE_COLOR", domain="POINT")
        for v, c in zip(color.data, self.colors):
            v.color_srgb = c
        for poly in mesh.polygons:
            poly.use_smooth = True
        for bone in rig.data.bones:
            obj.vertex_groups.new(name=bone.name)
        for i, weights in enumerate(self.weights):
            total = sum(w for _, w in weights) or 1.0
            for bone, weight in weights:
                obj.vertex_groups[bone].add([i], weight / total, "REPLACE")
        mod = obj.modifiers.new("Armature", "ARMATURE")
        mod.object = rig
        obj["rig"] = rig.name
        obj["asset"] = name
        obj["lod_ratios"] = [1.0, 0.55, 0.30]
        material = bpy.data.materials.get("Savanna vertex paint")
        if not material:
            material = bpy.data.materials.new("Savanna vertex paint")
            material.use_nodes = True
            node = material.node_tree.nodes.new("ShaderNodeVertexColor")
            node.layer_name = "Color"
            bsdf = material.node_tree.nodes.get("Principled BSDF")
            material.node_tree.links.new(node.outputs["Color"], bsdf.inputs["Base Color"])
            bsdf.inputs["Roughness"].default_value = 0.85
        obj.data.materials.append(material)
        obj.select_set(False)
        return obj


def body_weight(z):
    """Blend loin, ribs and neck along the spine."""
    if z < -0.55:
        return ("loin", None, 1.0)
    if z < -0.10:
        return ("loin", "ribs", 1.0 - smooth((z + 0.55) / 0.45))
    if z < 0.60:
        return ("ribs", None, 1.0)
    return ("ribs", "neck", 1.0 - smooth((z - 0.60) / 0.14))


def mane_weight(z):
    if z > 0.92:
        return ("neck", "skull", 0.75)
    if z > 0.66:
        return ("neck", None, 1.0)
    return ("neck", "ribs", 0.35)


def fur_color(s, z):
    if s < -0.35:
        return mix(BELLY, FUR_LIGHT, smooth((s + 1.0) / 0.65) * 0.55)
    if s > 0.55:
        return mix(FUR, FUR_DARK, smooth((s - 0.55) / 0.45) * 0.8)
    return mix(FUR_LIGHT, FUR, smooth((s + 0.35) / 0.9))


def loft(b, rings, pigment, bone_of, cap_start=True, cap_end=True):
    rows = []
    for row in rings:
        rows.append([b.vertex(p, pigment(p, i, len(row)) if callable(pigment) else pigment,
                               *bone_of(p)) for i, p in enumerate(row)])
    for a, c in zip(rows, rows[1:]):
        for i in range(len(a)):
            n = (i + 1) % len(a)
            b.face(a[i], a[n], c[n], c[i])
    if cap_start:
        b.face(*reversed(rows[0]))
    if cap_end:
        b.face(*rows[-1])
    return rows


# ---------------------------------------------------------------- torso
TORSO = [
    (-0.98, 1.40, 1.12, 0.225),
    (-0.86, 1.465, 1.09, 0.288),
    (-0.72, 1.485, 1.05, 0.322),
    (-0.55, 1.465, 1.06, 0.304),
    (-0.36, 1.455, 1.07, 0.294),
    (-0.14, 1.455, 1.05, 0.302),
    (0.06, 1.465, 1.005, 0.334),
    (0.26, 1.475, 0.965, 0.364),
    (0.44, 1.475, 0.935, 0.372),
    (0.60, 1.46, 0.95, 0.342),
    (0.71, 1.435, 1.005, 0.272),
]


def torso(b):
    rings = []
    for z, back, belly, width in TORSO:
        center, ry = (back + belly) / 2, (back - belly) / 2
        ring = []
        for i in range(20):
            a = TAU * i / 20
            ring.append((width * math.cos(a), center + ry * math.sin(a), z))
        rings.append(ring)
    loft(b, rings, lambda p, i, n: fur_color(math.sin(TAU * i / 20), p[2]),
         lambda p: body_weight(p[2]))
    # Shoulder blades and haunches sit proud of the barrel.
    for side in (-1, 1):
        b.oval((side * 0.245, 1.41, 0.44), (0.105, 0.175, 0.16),
               mix(FUR, FUR_DARK, 0.15), "ribs", rings=4, sides=10)
        b.oval((side * 0.255, 1.33, -0.70), (0.135, 0.205, 0.215),
               mix(FUR, FUR_DARK, 0.1), "loin", rings=4, sides=10)


def neck(b):
    path = [(0, 1.44, 0.68), (0, 1.55, 0.80), (0, 1.68, 0.93), (0, 1.79, 1.03)]
    radii = [(0.245, 0.235), (0.225, 0.225), (0.195, 0.205), (0.165, 0.175)]
    insets = [("ribs", None, 1.0), ("ribs", "neck", 0.45),
              ("neck", None, 1.0), ("neck", "skull", 0.8)]
    sweep(b, path, radii, lambda j, a, p: fur_color(math.sin(a), p[2]),
          insets, n=18, axis=(1, 0, 0))


# ---------------------------------------------------------------- legs
FRONT_JOINTS = ("upper", "lower", "cannon", "foot")


def paws(b, toe, bone, scale):
    x, y, z = toe
    b.oval((x, y + 0.008 * scale, z + 0.012), (0.082 * scale, 0.052 * scale, 0.096 * scale),
           mix(FUR, FUR_DARK, 0.25), bone, rings=3, sides=9)
    for k in (-1, 0, 1):
        b.oval((x + k * 0.033 * scale, y - 0.018 * scale, z + 0.062 * scale),
               (0.026 * scale, 0.022 * scale, 0.03 * scale),
               mix(FUR_LIGHT, CREAM, 0.35), bone, rings=3, sides=7)
        b.oval((x + k * 0.03 * scale, y - 0.03 * scale, z + 0.098 * scale),
               (0.011 * scale, 0.009 * scale, 0.016 * scale), DARK, bone, rings=2, sides=6)


def legs(b, legs_data):
    for is_front, sign, points, toe, joints in legs_data:
        scale = 1.0 if is_front else 1.06
        radii = [(0.135, 0.145), (0.095, 0.105), (0.058, 0.062), (0.062, 0.06)]
        if is_front:
            radii = [(0.12, 0.145), (0.088, 0.098), (0.055, 0.058), (0.06, 0.058)]
        else:
            radii = [(0.15, 0.17), (0.098, 0.108), (0.052, 0.056), (0.058, 0.056)]
        chain = points + [toe]
        for i in range(4):
            a, c = chain[i], chain[i + 1]
            r0, r1 = radii[i]
            bone = joints[i]
            base = mix(FUR, FUR_DARK, 0.18 if is_front else 0.10)
            pigment = lambda j, ang, p, b0=base: mix(b0, FUR_LIGHT,
                                                      0.35 if p[1] < a[1] else 0.0)
            sweep(b, [a, ((a[0] + c[0]) / 2, (a[1] + c[1]) / 2 + 0.01, (a[2] + c[2]) / 2), c],
                  [(r0, r0), ((r0 + r1) / 2, (r0 + r1) / 2), (r1, r1)],
                  pigment, weight_of(bone), n=10, axis=(1, 0, 0))
            # Joint cap hides seams when the limb folds.
            b.oval(c, (r1 * 1.06, r1 * 1.06, r1 * 1.06), base, bone, rings=3, sides=8)
        paws(b, toe, joints[3], scale)


def weight_of(bone):
    return bone


# ---------------------------------------------------------------- head
HEAD = [
    (0.99, 1.855, 0.115, 0.115),
    (1.06, 1.875, 0.145, 0.148),
    (1.13, 1.882, 0.157, 0.152),
    (1.20, 1.878, 0.152, 0.143),
    (1.26, 1.862, 0.128, 0.124),
    (1.32, 1.842, 0.108, 0.104),
    (1.38, 1.826, 0.096, 0.088),
    (1.44, 1.818, 0.080, 0.072),
    (1.475, 1.812, 0.063, 0.055),
]


def disc(b, center, normal, up, rx, ry, color, bone, sides=12):
    n = Vector(normal).normalized()
    u = Vector(up)
    u = (u - n * u.dot(n)).normalized()
    v = n.cross(u)
    idx = []
    for i in range(sides):
        a = TAU * i / sides
        p = Vector(center) + u * (math.cos(a) * rx) + v * (math.sin(a) * ry)
        idx.append(b.vertex(tuple(p), color, bone))
    for i in range(1, sides - 1):
        b.face(idx[0], idx[i], idx[i + 1])


def head(b):
    rings = []
    for z, cy, hw, hh in HEAD:
        ring = []
        for i in range(16):
            a = TAU * i / 16
            ring.append((hw * math.cos(a), cy + hh * math.sin(a), z))
        rings.append(ring)
    loft(b, rings, lambda p, i, n: mix(FUR, FUR_LIGHT, 0.25 if p[1] < 1.85 else 0.0),
         lambda p: ("skull", "neck", 0.85) if p[2] < 1.02 else ("skull", None, 1.0))
    for side in (-1, 1):
        # Brow ridge and cheekbone carry the feline expression.
        b.oval((side * 0.088, 1.926, 1.208), (0.062, 0.030, 0.079),
               mix(FUR, FUR_DARK, 0.35), "skull", rings=3, sides=9)
        b.oval((side * 0.118, 1.862, 1.246), (0.052, 0.058, 0.062),
               mix(FUR, FUR_LIGHT, 0.12), "skull", rings=3, sides=9)
        # Eye: socket, iris, slit pupil, each seated on the skull surface.
        normal = (side * 0.46, 0.10, 0.88)
        base = (side * 0.104, 1.898, 1.262)
        disc(b, (base[0], base[1], base[2]), normal, (0, 1, 0), 0.052, 0.034, DARK, "skull")
        disc(b, (base[0] + side * 0.006, base[1] + 0.002, base[2] + 0.004), normal, (0, 1, 0),
             0.038, 0.024, AMBER, "skull")
        disc(b, (base[0] + side * 0.009, base[1] + 0.003, base[2] + 0.006), normal, (0, 1, 0),
             0.011, 0.021, 0x140d09, "skull")
        # Ear cup.
        b.oval((side * 0.118, 2.018, 1.062), (0.052, 0.062, 0.030),
               mix(FUR, FUR_DARK, 0.42), "skull", rings=3, sides=9)
        b.oval((side * 0.122, 2.02, 1.068), (0.034, 0.042, 0.016),
               mix(0x6b4736, DARK, 0.25), "skull", rings=3, sides=8)
        # Whisker pad.
        b.oval((side * 0.055, 1.793, 1.404), (0.056, 0.048, 0.05),
               CREAM, "skull", rings=3, sides=9)
    b.oval((0, 1.758, 1.372), (0.062, 0.034, 0.078), mix(CREAM, FUR_LIGHT, 0.15),
           "jaw", rings=3, sides=9)
    b.oval((0, 1.847, 1.474), (0.040, 0.030, 0.030), DARK, "skull", rings=3, sides=8)


# ---------------------------------------------------------------- mane
MANE_PROFILE = [
    (1.145, 1.815, 0.238),
    (1.045, 1.765, 0.292),
    (0.945, 1.705, 0.342),
    (0.835, 1.640, 0.398),
    (0.720, 1.565, 0.438),
    (0.600, 1.500, 0.455),
    (0.470, 1.455, 0.447),
    (0.340, 1.425, 0.408),
    (0.220, 1.410, 0.340),
    (0.130, 1.405, 0.262),
]
SEG = 28


def mane_surface(z, base):
    """Ruff radius: shorter over the spine, longer at the throat and sides."""
    out = []
    for i in range(SEG):
        a = TAU * i / SEG
        s = math.sin(a)
        clump = 1.0 + 0.045 * math.cos(9 * a + z * 7.0) + 0.025 * math.cos(17 * a)
        r = base * (1.0 - 0.13 * s) * clump
        out.append(r)
    return out


def mane(b):
    rows_outer, rows_inner = [], []
    for z, cy, base in MANE_PROFILE:
        radii = mane_surface(z, base)
        outer, inner = [], []
        for i, r in enumerate(radii):
            a = TAU * i / SEG
            tone = 0.5 + 0.5 * math.sin(a)
            color = mix(mix(MANE, MANE_TOP, tone * 0.85), MANE_TIP, (1 - tone) * 0.35)
            color = mix(color, MANE_TOP if (i % 3 == 0) else MANE, 0.18)
            w = mane_weight(z)
            outer.append(b.vertex((r * math.cos(a), cy + r * 1.04 * math.sin(a), z), color, *w))
            inner.append(b.vertex(((r - 0.034) * math.cos(a), cy + (r - 0.034) * 1.04 * math.sin(a), z),
                                  mix(color, MANE_TIP, 0.45), *w))
        rows_outer.append(outer)
        rows_inner.append(inner)
    for a, c in zip(rows_outer, rows_outer[1:]):
        for i in range(SEG):
            n = (i + 1) % SEG
            b.face(a[i], a[n], c[n], c[i])
    for a, c in zip(rows_inner, rows_inner[1:]):
        for i in range(SEG):
            n = (i + 1) % SEG
            b.face(c[i], c[n], a[n], a[i])
    for rim, flip in ((0, False), (-1, True)):
        outer, inner = rows_outer[rim], rows_inner[rim]
        for i in range(SEG):
            n = (i + 1) % SEG
            quad = (outer[i], outer[n], inner[n], inner[i])
            b.face(*(tuple(reversed(quad)) if flip else quad))
    # Short hanging tufts along the lower edge; they read as hair clumps,
    # not radial spikes, because they follow the body instead of the normal.
    for k in range(52):
        a = TAU * (k + 0.37) / 52
        s = math.sin(a)
        if s > 0.35:
            continue
        row = 5 + (k * 3) % 4
        z, cy, base = MANE_PROFILE[row]
        radii = mane_surface(z, base)
        r = radii[int(a / TAU * SEG) % SEG] * 0.94
        start = (r * math.cos(a), cy + r * 1.04 * s, z - 0.02)
        length = 0.11 + 0.05 * (0.5 - 0.5 * s)
        p1 = (start[0] * 1.02, start[1] - length * 0.55, start[2] + 0.012)
        p2 = (start[0] * 1.04, start[1] - length, start[2] + 0.03)
        c0 = mix(MANE, MANE_TOP, 0.35)
        c1 = mix(c0, MANE_TIP, 0.45)
        c2 = mix(c1, MANE_TIP, 0.8)
        weight = mane_weight(z)

        def pigment(j, ang, p, c0=c0, c1=c1, c2=c2):
            return (c0, c1, c2)[min(j, 2)]

        sweep(b, [start, p1, p2], [(0.032, 0.032), (0.022, 0.022), (0.007, 0.007)],
              pigment, [weight, weight, weight], n=6, axis=(1, 0, 0))
    # Chest bib hangs over the sternum and covers the throat seam.
    bib_rows = []
    for j in range(7):
        t = j / 6
        y = 1.44 - 0.60 * t
        width = 0.215 * (1 - t) + 0.085 * t
        depth = 0.055 * (1 - t) + 0.03 * t
        z = 0.80 - 0.04 * t
        ring = []
        for i in range(12):
            ang = TAU * i / 12
            ring.append((width * math.cos(ang), y + 0.02 * math.sin(ang * 2), z + depth * math.sin(ang)))
        bib_rows.append(ring)
    rows2 = []
    for j, ring in enumerate(bib_rows):
        row = []
        for i, p in enumerate(ring):
            tone = 0.35 + 0.25 * math.sin(TAU * i / 12 * 3)
            row.append(b.vertex(p, mix(MANE, MANE_TIP, tone), *mane_weight(0.9)))
        rows2.append(row)
    for a, c in zip(rows2, rows2[1:]):
        for i in range(12):
            n = (i + 1) % 12
            b.face(a[i], a[n], c[n], c[i])
            b.face(c[i], c[n], a[n], a[i])


# ---------------------------------------------------------------- tail
def tail(b, tail_points):
    pts = tail_points
    for i in range(4):
        a, c = pts[i], pts[i + 1]
        r0 = 0.052 - i * 0.006
        r1 = r0 - 0.006
        sweep(b, [a, ((a[0] + c[0]) / 2, (a[1] + c[1]) / 2 + 0.01, (a[2] + c[2]) / 2), c],
              [(r0, r0), ((r0 + r1) / 2, (r0 + r1) / 2), (r1, r1)],
              lambda j, ang, p: mix(FUR, FUR_DARK, 0.2), f"tail{i}", n=8)
    end = pts[-1]
    b.oval(end, (0.055, 0.065, 0.075), DARK, "tail3", rings=3, sides=9)


# ---------------------------------------------------------------- export
def write_string(out, text):
    data = text.encode()
    out.extend(struct.pack("<H", len(data)))
    out.extend(data)


def export_model(path, obj):
    for collection in bpy.data.collections:
        collection.hide_viewport = False
    rig = bpy.data.objects.get(obj.get("rig", ""))
    bones_ = list(rig.data.bones) if rig else []
    out = bytearray(b"SPM2")
    out.extend(struct.pack("<H", 1))
    write_string(out, obj["asset"])
    out.extend(struct.pack("<B", len(bones_)))
    indices = {b.name: i for i, b in enumerate(bones_)}
    if rig:
        rig.animation_data.action = None
        for bone in rig.pose.bones:
            bone.rotation_euler = (0, 0, 0)
            bone.rotation_quaternion = (1, 0, 0, 0)
            bone.location = (0, 0, 0)
    for mod in obj.modifiers:
        if mod.type == "ARMATURE":
            mod.show_viewport = False
    report = {"format": "SPM2", "source": "lion-redesign", "models": []}
    counts = []
    for ratio in obj["lod_ratios"]:
        decimate = None
        if ratio < 1:
            decimate = obj.modifiers.new("Export LOD", "DECIMATE")
            decimate.ratio = ratio
        for collection in obj.users_collection:
            collection.hide_viewport = False
        evaluated = obj.evaluated_get(bpy.context.evaluated_depsgraph_get())
        mesh = evaluated.to_mesh(preserve_all_data_layers=True,
                                 depsgraph=bpy.context.evaluated_depsgraph_get())
        mesh.calc_loop_triangles()
        counts.append(len(mesh.loop_triangles))
        color = mesh.color_attributes.get("Color")
        uv = mesh.uv_layers.active
        vertices, faces, lookup = [], [], {}
        for tri in mesh.loop_triangles:
            for vi, li in zip(tri.vertices, tri.loops):
                v = mesh.vertices[vi]
                p = CI @ v.co
                n = CI.to_3x3() @ mesh.corner_normals[li].vector
                c = color.data[vi if color.domain == "POINT" else li].color_srgb
                weights = sorted(((indices[obj.vertex_groups[g.group].name], g.weight)
                                  for g in v.groups
                                  if obj.vertex_groups[g.group].name in indices),
                                 key=lambda g: -g[1])[:2]
                if not weights:
                    weights = [(0, 1.0)]
                first, second = weights[0], weights[1] if len(weights) > 1 else weights[0]
                w = first[1] / sum(g[1] for g in weights)
                texcoord = uv.data[li].uv if uv else (0.004, 0.996)
                vertex = struct.pack("<8f4BB Bf", *p, *n, *texcoord,
                                     *(round(max(0, min(1, k)) * 255) for k in c),
                                     first[0], second[0], w)
                if vertex not in lookup:
                    lookup[vertex] = len(vertices)
                    vertices.append(vertex)
                faces.append(lookup[vertex])
        out.extend(struct.pack("<II", len(vertices), len(faces)))
        for vertex in vertices:
            out.extend(vertex)
        out.extend(struct.pack("<" + "I" * len(faces), *faces))
        evaluated.to_mesh_clear()
        if decimate:
            obj.modifiers.remove(decimate)
    actions = sorted((a for a in bpy.data.actions
                      if a.name.startswith(rig.name + " / ") and "clip" in a),
                     key=lambda a: a["clip"])
    out.extend(struct.pack("<B", len(actions)))
    for action in actions:
        write_string(out, action["clip"])
        frames = action["frames"]
        out.extend(struct.pack("<HB", frames, action["loop"]))
        rig.animation_data.action = action
        slot = next((s for s in action.slots if s.identifier == action.get("slot")), None)
        if slot is None and len(action.slots):
            slot = action.slots[0]
        if slot:
            rig.animation_data.action_slot = slot
        for frame in range(1, frames + 1):
            bpy.context.scene.frame_set(frame)
            for bone in bones_:
                m = CI @ (rig.pose.bones[bone.name].matrix @ bone.matrix_local.inverted()) @ C
                out.extend(struct.pack("<12f", *(m[r][c] for r in range(3) for c in range(4))))
    rig.animation_data.action = None
    for mod in obj.modifiers:
        if mod.type == "ARMATURE":
            mod.show_viewport = True
    path.write_bytes(out)
    report["models"].append({"name": obj["asset"], "triangles": counts,
                             "bones": len(bones_), "clips": [a["clip"] for a in actions]})
    import hashlib
    report["bytes"], report["sha256"] = len(out), hashlib.sha256(out).hexdigest()
    path.with_suffix(".json").write_text(json.dumps(report, indent=2) + "\n")
    print("exported", path, counts, len(out), flush=True)


def main():
    for obj in list(bpy.data.objects):
        bpy.data.objects.remove(obj, do_unlink=True)
    for action in list(bpy.data.actions):
        bpy.data.actions.remove(action)
    rig, legs_data, tail_points = Q.skeleton("lion")
    b = Builder()
    torso(b)
    neck(b)
    legs(b, legs_data)
    head(b)
    mane(b)
    tail(b, tail_points)
    obj = b.object("lion", rig)
    animate("lion", rig, legs_data, SPEC["lion"], json.load(open(ROOT / "assets/models/gaits.json"))["lion"])
    OUT.parent.mkdir(parents=True, exist_ok=True)
    export_model(OUT, obj)
    blend = Path("/tmp/lion-redesign/lion-redesign.blend")
    blend.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=str(blend))
    print("saved", blend)


main()
