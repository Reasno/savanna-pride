"""Lion jump and dodge poses, in-place; simulation owns displacement and height."""
import math

CLIPS = {"prepare", "air", "land", "dodge_left", "dodge_right", "dodge_back", "dodge_forward"}


def curve(t, keys):
    """Smooth key-pose spacing, with exact shared endpoints between actions."""
    for (a, x), (b, y) in zip(keys, keys[1:]):
        if t <= b:
            u = max(0., min(1., (t-a)/(b-a)))
            return x+(y-x)*u*u*(3-2*u)
    return keys[-1][1]


def body(clip, t, sh):
    if clip == "prepare":
        down = curve(t, [(0, 0), (.58, -.23), (1, -.035)])
        pitch = curve(t, [(0, 0), (.58, .065), (1, -.15)])
        return down*sh, pitch, -.025*math.sin(math.pi*t), -pitch*.72, 0.
    if clip == "air":
        down = curve(t, [(0, -.035), (.22, 0), (1, 0)])
        pitch = curve(t, [(0, -.15), (.3, -.08), (.56, 0), (1, .13)])
        flex = -.11*math.sin(math.pi*t)
        return down*sh, pitch, flex, -.72*(pitch+flex), 0.
    if clip == "land":
        down = curve(t, [(0, 0), (.38, -.22), (1, 0)])
        pitch = curve(t, [(0, .13), (.24, .17), (.6, .04), (1, 0)])
        flex = .08*math.sin(math.pi*t)
        return down*sh, pitch, flex, -.72*(pitch+flex), 0.
    pulse = curve(t, [(0, 0), (.18, 1), (.67, .85), (1, 0)])
    side = -1 if clip == "dodge_left" else 1 if clip == "dodge_right" else 0
    pitch = (.09 if clip == "dodge_back" else -.035)*pulse
    return -.22*sh*pulse, pitch, -.045*pulse, -pitch*.8, side*.16*pulse


def paw(clip, t, fore, side, sh):
    """Return lift, forward reach, lateral reach, cannon pitch, toe pitch."""
    if clip == "prepare":
        lift = curve(t, [(0, 0), (.55 if fore else .9, 0), (1, .26 if fore else 0)])
        reach = curve(t, [(0, 0), (.6, -.03), (1, .12 if fore else -.12)])
        return lift*sh, reach*sh, 0., .18*t if fore else -.12*t, .10*t if fore else 0.
    if clip == "air":
        if fore:
            lift = curve(t, [(0, .26), (.26, .50), (.52, .48), (.84, .08), (1, 0)])
            reach = curve(t, [(0, .12), (.32, .06), (.65, .22), (1, .32)])
            shank = curve(t, [(0, .18), (.4, .60), (1, 0)])
        else:
            # Finish the hind push before gathering the rear legs. Keep them
            # folded during descent, while the forelegs reach for the ground.
            lift = curve(t, [(0, 0), (.16, .04), (.48, .49), (.76, .46), (1, .34)])
            reach = curve(t, [(0, -.12), (.18, -.26), (.52, .15), (.76, .05), (1, -.08)])
            shank = curve(t, [(0, -.12), (.45, -.62), (1, 0)])
        toe = curve(t, [(0, .10 if fore else 0), (.4, .25), (1, 0)])
        return lift*sh, reach*sh, 0., shank, toe
    if clip == "land":
        lift = curve(t, [(0, 0 if fore else .34), (.10 if fore else .56, 0), (1, 0)])
        reach = curve(t, [(0, .32 if fore else -.08), (.55, .10 if fore else .05), (1, 0)])
        return lift*sh, reach*sh, 0., 0., 0.
    direction = -1 if clip == "dodge_left" else 1 if clip == "dodge_right" else 0
    lead = side == direction if direction else not fore if clip == "dodge_back" else fore
    # Leading feet lift and reach first; the opposite pair finishes the push.
    lift = curve(t, [(0, 0), (.18 if lead else .34, .10),
                     (.64 if lead else .86, 0), (1, 0)])
    reach = curve(t, [(0, 0), (.42 if lead else .62, .30 if lead else -.16), (1, 0)])
    lateral = direction*reach if direction else 0.
    forward = 0. if direction else reach*(-1 if clip == "dodge_back" else 1)
    return lift*sh, forward*sh, lateral*sh, (-.16 if not fore else .12)*math.sin(math.pi*t), 0.


def author(root):
    """Rebake only the lion's action clips on its existing fitted skeleton."""
    import json
    import bpy
    from mathutils import Vector, Matrix
    from quadruped_motion import animate
    from quadrupeds import SPEC

    rig = bpy.data.objects["lion rig"]
    rig.animation_data.action = None
    for bone in rig.pose.bones:
        bone.matrix_basis = Matrix.Identity(4)
    game = lambda v: Vector((v.x, v.z, -v.y))
    legs = []
    for fore in (True, False):
        for side in (-1, 1):
            label = ("F" if fore else "H")+("L" if side < 0 else "R")
            joints = [label+s for s in ("_upper", "_lower", "_cannon", "_foot")]
            points = [game(rig.data.bones[j].head_local) for j in joints]
            legs.append((fore, side, points, game(rig.data.bones[joints[-1]].tail_local), joints))
    spec = list(SPEC["lion"])
    neck, hip, head = (game(rig.data.bones[j].head_local) for j in ("neck", "loin", "skull"))
    spec[:4] = [neck.y, hip.y, neck.z, hip.z]
    spec[6] = head
    for action in list(bpy.data.actions):
        if action.name.startswith(rig.name+" / ") and action.get("clip") in CLIPS | {"jump"}:
            bpy.data.actions.remove(action, do_unlink=True)
    gait = json.loads((root/"assets/models/gaits.json").read_text())["lion"]
    animate("lion", rig, legs, spec, gait, only=CLIPS, tail_clearance=True)
    bpy.context.scene.render.fps = 30
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=str(root/"assets/blender/savanna.blend"))
