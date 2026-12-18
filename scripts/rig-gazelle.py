"""Refit the gazelle's hind skin and regenerate its actions.

Run with the game scene loaded:
    blender -b assets/blender/savanna.blend --python scripts/rig-gazelle.py -- output.blend
"""
import json
from pathlib import Path
import sys

import bpy
from mathutils import Vector

root = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(root/"scripts"))
from quadruped_motion import animate, smooth
from quadrupeds import SPEC


def fade(a, b, value):
    return smooth((value-a)/(b-a))


def fit_hind_skin(obj, rig):
    """Blend the thigh into the pelvis and keep the hoof rigid on its bone."""
    names = {group.index:group.name for group in obj.vertex_groups}
    groups = {group.name:group for group in obj.vertex_groups}
    for v in obj.data.vertices:
        x,y,z = v.co
        if y <= .24 or not .104 < z < 1.30:
            continue
        leg = "HR" if x > 0 else "HL"
        original = {names[g.group]:g.weight for g in v.groups}
        if not any(n.startswith(leg+"_") for n in original):
            continue
        # The inner thigh stays with the pelvis, while the outer thigh
        # follows the leg. The transitions are wider at the loaded joints.
        strength = fade(.24,.35,y)*(1-fade(1.21,1.30,z))
        strength *= fade(.104,.17,z)
        knee,hock,ankle = [rig.data.bones[f"{leg}_{part}"].head_local.z
                           for part in ("lower","cannon","foot")]
        upper = (1-fade(1.00,1.245,z))*(.52+.48*fade(.055,.163,abs(x)))
        upper = 1-(1-upper)*fade(knee-.04,knee+.175,z)
        lower = 1-fade(knee-.128,knee+.122,z)
        cannon = 1-fade(hock-.083,hock+.094,z)
        foot = 1-fade(ankle-.024,ankle+.073,z)
        target = {"loin":(1-upper)*(1-lower),leg+"_upper":upper*(1-lower),
                  leg+"_lower":lower*(1-cannon),leg+"_cannon":cannon*(1-foot),
                  leg+"_foot":foot}
        weights = {key:w*(1-strength) for key,w in original.items()}
        for key,w in target.items():
            weights[key] = weights.get(key,0)+w*strength
        best = sorted(((key,w) for key,w in weights.items() if w>=1/255),
                      key=lambda v:-v[1])[:4]
        total = sum(w for _,w in best)
        for key in original:
            groups[key].remove([v.index])
        for key,w in best:
            groups[key].add([v.index],w/total,"REPLACE")


if __name__ == "__main__":
    output = Path(sys.argv[sys.argv.index("--")+1])
    obj = bpy.data.objects["gazelle"]
    rig = bpy.data.objects[obj["rig"]]
    for c in tuple(obj.users_collection)+tuple(rig.users_collection):
        c.hide_viewport = False
    for action in list(bpy.data.actions):
        if action.name.startswith(rig.name+" / "):
            bpy.data.actions.remove(action,do_unlink=True)
    fit_hind_skin(obj,rig)

    def game(v):
        return Vector((v.x,v.z,-v.y))

    legs = []
    for fore in (True,False):
        for side in (-1,1):
            label = ("F" if fore else "H")+("L" if side<0 else "R")
            joints = [label+"_"+part for part in ("upper","lower","cannon","foot")]
            points = [game(rig.data.bones[j].head_local) for j in joints]
            toe = game(rig.data.bones[joints[-1]].tail_local)
            legs.append((fore,side,points,toe,joints))
    gait = json.loads((root/"assets/models/gaits.json").read_text())["gazelle"]
    animate("gazelle",rig,legs,SPEC["gazelle"],gait)
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=str(output),compress=True)
