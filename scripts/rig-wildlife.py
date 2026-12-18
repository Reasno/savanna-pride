"""Fit game quadruped rigs to the selected B-A and H-A Blender meshes.

Run in Blender with savanna.blend loaded:
    blender -b savanna.blend --python rig-wildlife.py -- B-A.blend H-A.blend output.blend
"""
import json
import sys
from pathlib import Path

import bpy
from mathutils import Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
from quadrupeds import SPEC, skeleton
from quadruped_motion import animate, smooth


# Landmarks in candidate coordinates: hip, elbow/stifle, carpus/hock, foot, toe.
FIT = {
    "buffalo": {
        "scale": 1.2901,
        "body": [(0, -.55, 1.20), (0, .69, 1.13), (0, -1.25, 1.04)],
        "front": [(.287, -.56, 1.20), (.33, -.544, .59), (.33, -.653, .414),
                  (.33, -.69, .116), (.33, -.805, .035)],
        "hind": [(.255, .69, 1.13), (.316, .545, .60), (.329, .864, .399),
                 (.33, .787, .112), (.33, .675, .034)],
        "tail": [(0, .91, 1.15), (.012, 1.13, 1.035), (.052, 1.18, .73),
                 (.09, 1.205, .50), (.112, 1.23, .28)],
        "muzzle": (0, -1.82, .70),
    },
    "hyena": {
        "scale": 1.4382,
        "body": [(0, -.35, .76), (0, .52, .63), (0, -.795, .99)],
        "front": [(.139, -.365, .76), (.183, -.32, .409), (.184, -.42, .217),
                  (.184, -.467, .077), (.184, -.559, .022)],
        "hind": [(.133, .510, .63), (.164, .345, .345), (.174, .627, .185),
                 (.174, .546, .071), (.174, .458, .021)],
        "tail": [(0, .655, .58), (.017, .824, .529), (.037, .97, .442),
                 (.061, 1.048, .31), (.071, 1.038, .215)],
    },
}


def blend(a, b, factor):
    result = {key: value*(1-factor) for key, value in a.items()}
    for key, value in b.items():
        result[key] = result.get(key, 0.0) + value*factor
    return result


def ramp(low, high, value):
    return smooth((value-low)/(high-low))


def weights(p, species, fit, rigid):
    x, y, z = p
    if rigid and z > .35:
        return {"skull": 1.0}
    hound = species == "hyena"
    fore = y < 0
    side = "L" if x < 0 else "R"
    leg = ("F" if fore else "H") + side
    h, knee, hock, foot = fit["front" if fore else "hind"][:4]
    if rigid:
        return {leg+"_foot": 1.0}

    ribs = 1-ramp(-.29 if hound else -.40, .42 if hound else .55, y)
    torso = blend({"loin": 1}, {"ribs": 1}, ribs)
    neck = 1-ramp(-.68 if hound else -.97, -.38 if hound else -.59, y)
    skull = 1-ramp(-.80 if hound else -1.095, -.57 if hound else -.84, y)
    torso = blend(blend(torso, {"neck": 1}, neck), {"skull": 1}, skull)
    # The closed muzzle opens by flexing the ventral jaw surface.
    jaw = (1-ramp(-1.025 if hound else -1.61, -.864 if hound else -1.28, y))
    jaw *= 1-ramp(.825 if hound else .70, .875 if hound else .765, z)
    torso = blend(torso, {"jaw": 1}, jaw*(.63 if hound else .72))

    if y > fit["tail"][0][1]-.055:
        y_start = fit["tail"][0][1]
        tail_amount = ramp(y_start-.045, y_start+.12, y)
        tail_amount *= 1-ramp(.067 if hound else .086, .22 if hound else .24, abs(x))
        tail = list(map(Vector, fit["tail"]))
        # Bend weights follow the nearest tail segment and share its joints.
        pp = Vector(p)
        matches = []
        for i, (a,b) in enumerate(zip(tail, tail[1:])):
            axis = b-a
            t = max(0., min(1., (pp-a).dot(axis)/axis.length_squared))
            matches.append(((pp-(a+t*axis)).length_squared, i+t))
        distance_sq, t = min(matches)
        tail_amount *= 1-ramp(.077 if hound else .048, .143 if hound else .105,
                              distance_sq**.5)
        joint = max(0, min(3, int(t-.5)))
        tail_weights = blend({f"tail{joint}": 1}, {f"tail{min(3,joint+1)}": 1},
                             smooth(t-.5-joint))
        torso = blend(torso, tail_weights, tail_amount)

    leg_weights = {leg+"_upper": 1}
    for z_joint, width, suffix in (
        (knee[2], .093 if hound else .126, "_lower"),
        (hock[2], .058 if hound else .107, "_cannon"),
        (foot[2]+.012, .038 if hound else .070, "_foot"),
    ):
        leg_weights = blend(leg_weights, {leg+suffix: 1},
                            1-ramp(z_joint-width, z_joint+width, z))
    below_chest = 1-ramp(knee[2]+.01, h[2]-.03, z)
    lateral = ramp(.063 if hound else .12, .135 if hound else .265, abs(x))
    # Exclude dewlaps and the posterior trunk from shoulder weights.
    center_y = foot[1] + (hock[1]-foot[1])*ramp(foot[2],hock[2],z)
    center_y += (knee[1]-hock[1])*ramp(hock[2],knee[2],z)
    center_y += (h[1]-knee[1])*ramp(knee[2],h[2],z)
    longitudinal = 1-ramp(.125 if hound else .19, .24 if hound else .39,
                          abs(y-center_y))
    in_leg = 1-ramp(knee[2]-.075, knee[2]+.013, z)
    side_at_foot = ramp(.047 if hound else .085, .095 if hound else .17, abs(x))
    leg_amount = max(in_leg*side_at_foot*longitudinal,
                     below_chest*lateral*longitudinal)
    return blend(torso, leg_weights, leg_amount)


def connectivity(mesh):
    adjacency = [[] for _ in mesh.vertices]
    for edge in mesh.edges:
        a,b = edge.vertices
        adjacency[a].append(b)
        adjacency[b].append(a)
    unseen = set(range(len(adjacency)))
    groups = []
    while unseen:
        start = unseen.pop()
        pending = [start]
        group = [start]
        while pending:
            for v in adjacency[pending.pop()]:
                if v in unseen:
                    unseen.remove(v)
                    pending.append(v)
                    group.append(v)
        groups.append(group)
    return adjacency, groups


def install(name, candidate, gaits):
    fit = FIT[name]
    baseline = bpy.data.objects[name]
    old_rig = bpy.data.objects[baseline["rig"]]
    names = [b.name for b in old_rig.data.bones]
    collections, rig_collections = list(baseline.users_collection), list(old_rig.users_collection)
    old_mesh = baseline.data
    old_armature = old_rig.data
    for action in list(bpy.data.actions):
        if action.name.startswith(old_rig.name+" / "):
            bpy.data.actions.remove(action, do_unlink=True)
    bpy.data.objects.remove(baseline, do_unlink=True)
    bpy.data.objects.remove(old_rig, do_unlink=True)
    bpy.data.meshes.remove(old_mesh)
    bpy.data.armatures.remove(old_armature)

    with bpy.data.libraries.load(str(candidate), link=False) as (source, request):
        request.objects = [n for n in source.objects if n.endswith(" | textured animal")]
    obj, = request.objects
    obj.name = name
    obj.data.name = name
    for c in collections:
        c.objects.link(obj)
    mesh = obj.data
    mesh.calc_loop_triangles()
    assert len(mesh.loop_triangles) == 3472 and mesh.uv_layers.active
    material, = mesh.materials
    material.name = name.title()+" coat"
    material["atlas_tile"] = name
    image, = (n.image for n in material.node_tree.nodes if n.type == "TEX_IMAGE")
    assert image.packed_file and tuple(image.size) == (1024,1024)
    image.name = name+" base color"
    image.filepath = "//../models/wildlife/"+name+".png"

    scale = fit["scale"]
    def game(p):
        return Vector((p[0],p[2],-p[1]))*scale
    f = {"body": list(map(game,fit["body"])), "tail": list(map(game,fit["tail"])),
         "legs": {}}
    for label in ("FL","FR","HL","HR"):
        pts = fit["front" if label[0]=="F" else "hind"]
        sign = -1 if label[1]=="L" else 1
        pts = [game((sign*x,y,z)) for x,y,z in pts]
        f["legs"][label] = pts[:-1], pts[-1]
    bpy.ops.object.select_all(action="DESELECT")
    rig, legs, _ = skeleton(name, fit=f)
    assert [b.name for b in rig.data.bones] == names
    for c in list(rig.users_collection):
        c.objects.unlink(rig)
    for c in rig_collections:
        c.objects.link(rig)
    obj["asset"], obj["rig"] = name, rig.name
    obj["lod_ratios"] = [1., .58, .30]
    groups = {key: obj.vertex_groups.new(name=key) for key in names}
    color = mesh.color_attributes.new(name="Color", type="BYTE_COLOR", domain="POINT")
    adjacency, islands = connectivity(mesh)
    islands.sort(key=len, reverse=True)
    assert len(islands[0]) > len(mesh.vertices)//2
    body = set(islands[0])
    skin = [weights(v.co, name, fit, v.index not in body) for v in mesh.vertices]
    for _ in range(3):
        softened = skin.copy()
        for i in body:
            x,y,z = mesh.vertices[i].co
            if z < (.15 if name=="buffalo" else .09) or y < (-1.1 if name=="buffalo" else -.78):
                continue
            near = adjacency[i]
            local = {}
            for j in near:
                for bone,w in skin[j].items():
                    local[bone] = local.get(bone,0) + w/len(near)
            softened[i] = blend(skin[i], local, .33)
        skin = softened
    for v in mesh.vertices:
        rank = sorted(skin[v.index].items(), key=lambda x: -x[1])[:4]
        rank = [(key, w) for key,w in rank if w >= 1/255]
        total = sum(w for _,w in rank)
        for key,w in rank:
            groups[key].add([v.index],w/total,"REPLACE")
        v.co *= scale
        color.data[v.index].color_srgb = (1,1,1,1)
    modifier = obj.modifiers.new("Armature", "ARMATURE")
    modifier.object = rig

    fore, hind, head = f["body"]
    spec = list(SPEC[name])
    spec[:4] = [fore.y,hind.y,fore.z,hind.z]
    spec[6] = head
    mouth = game(fit["muzzle"])-head if "muzzle" in fit else None
    animate(name,rig,legs,spec,gaits[name],plant_feet=True,
            drink_fit=((mouth.y,mouth.z),.16,1.90) if mouth else None)
    print("RIGGED",name,len(mesh.loop_triangles),len(names),flush=True)


if __name__ == "__main__":
    buffalo, hyena, output = map(Path, sys.argv[sys.argv.index("--")+1:])
    gaits = json.loads((Path(__file__).resolve().parents[1]/"assets/models/gaits.json").read_text())
    flags = [(c,c.hide_viewport) for c in bpy.data.collections]
    for collection,_ in flags:
        collection.hide_viewport = False
    for name,path in (("buffalo",buffalo),("hyena",hyena)):
        install(name,path,gaits)
    for collection,flag in flags:
        collection.hide_viewport = flag
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=str(output),compress=True)
