"""Measure the baked .blend actions in metres, including virtual root travel."""
import bpy
import json
import sys
from pathlib import Path
from mathutils import Vector

root=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(root/"scripts"))
from quadrupeds import SPEC
from quadruped_motion import RUN
gaits=json.loads((root/"assets/models/gaits.json").read_text())
for c in bpy.data.collections: c.hide_viewport=False
results={}
names=sys.argv[sys.argv.index("--")+1:] if "--" in sys.argv else list(SPEC)
for name in names:
    spec=SPEC[name]
    rig=bpy.data.objects[name+" rig"]
    stats={}
    family=spec[-1]
    for clip in ("walk","run","stalk"):
        action=bpy.data.actions[rig.name+" / "+clip]
        rig.animation_data.action=action
        rig.animation_data.action_slot=next(s for s in action.slots if s.identifier==action["slot"])
        offsets,duty,*_=RUN[family] if clip=="run" else (
            (0,.5,.09,.59) if family=="giraffid" else (0,.5,.20,.70) if family=="elephant" else (0,.5,.24,.74),
            .72 if clip=="stalk" else .635)
        stride=gaits[name][clip=="run"]*(.71 if clip=="stalk" else 1)
        count=action["frames"]; tracks=[[] for _ in range(4)]
        for i in range(count):
            bpy.context.scene.frame_set(i+1)
            for j,leg in enumerate(("HL","HR","FL","FR")):
                bone=rig.pose.bones[leg+"_foot"]
                toe=bone.bone.head_local.copy()
                toe.z=0
                p=bone.matrix @ bone.bone.matrix_local.inverted() @ toe
                u=(i/count-offsets[j])%1
                tracks[j].append((u,p.z,-p.y+stride*u,p.x))
        slip=height=0
        for track in tracks:
            contact=[p for p in track if p[0]<duty]
            slip=max(slip,max(p[2] for p in contact)-min(p[2] for p in contact))
            height=max(height,max(abs(p[1]) for p in contact))
        min_feet=min(sum(track[i][1]<.035 for track in tracks) for i in range(count))
        stats[clip]={"stride_m":stride,"stance_travel_error_m":round(slip,4),"stance_height_error_m":round(height,4),
                     "minimum_grounded_feet":min_feet}
    results[name]=stats
print("GAIT_RESULT "+json.dumps(results,sort_keys=True),flush=True)
for name,clips in results.items():
    for clip,m in clips.items():
        assert m["stance_travel_error_m"]<.065 and m["stance_height_error_m"]<.07,(name,clip,m)
    assert clips["walk"]["minimum_grounded_feet"]>=2,(name,clips["walk"])
if "elephant" in results:
    assert results["elephant"]["run"]["minimum_grounded_feet"]>=1
if "lion" in results:
    assert results["lion"]["run"]["minimum_grounded_feet"]==0
