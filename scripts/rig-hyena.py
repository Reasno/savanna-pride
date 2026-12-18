"""Fit the reference-modeled spotted hyena to the game's quadruped controls.

Run with the game scene loaded:
    blender -b assets/blender/savanna.blend --python scripts/rig-hyena.py -- SOURCE.blend OUTPUT.blend
"""
import json
import sys
from pathlib import Path
import bpy
from mathutils import Vector

root=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(root/"scripts"))
from quadrupeds import skeleton,SPEC
from quadruped_motion import animate,smooth

SCALE=1.38
BODY=[(0,-.06,.95),(0,.49,.80),(0,-.47,1.065)]
FRONT=[(.151,-.065,.95),(.178,-.045,.553),(.178,-.095,.168),
       (.178,-.148,.060),(.178,-.212,.027)]
SOURCE_HIND=[(.129,.493,.80),(.170,.407,.447),(.183,.627,.275),
             (.181,.582,.064),(.181,.512,.024)]
HIND=[(.129,.493,.80),(.170,.485,.447),(.183,.594,.275),
      (.181,.583,.064),(.181,.513,.024)]
TAIL=[(0,.605,.814),(.012,.673,.719),(.025,.728,.574),
      (.036,.738,.448),(.039,.704,.355)]


def ramp(a,b,t):return smooth((t-a)/(b-a))


def reshape_hind_legs(mesh):
    """Move the knee under the thigh and bring the hock above the paw.

    Blend along the original limb sections so the UVs, pads, torso and
    tail stay in place. The side mask fades out on the inner thigh.
    """
    sections=list(reversed([
        (old[2],new[1]-old[1]) for old,new in zip(SOURCE_HIND[:4],HIND[:4])
    ]))
    for vertex in mesh.vertices:
        x,y,z=vertex.co
        if y<.24 or z>=sections[-1][0]:
            continue
        offset=sections[0][1]
        for (a,da),(b,db) in zip(sections,sections[1:]):
            offset+=(db-da)*ramp(a,b,z)
        # The lower part of the tail overlaps the limb in side projection.
        limb=ramp(.083,.122,abs(x))*ramp(.24,.36,y)
        vertex.co.y+=offset*limb
    mesh.update()


def blend(a,b,t):
    out={key:value*(1-t) for key,value in a.items()}
    for key,value in b.items():out[key]=out.get(key,0)+value*t
    return out
def topology(mesh):
    adjacent=[[] for v in mesh.vertices]
    for e in mesh.edges:
        a,b=e.vertices;adjacent[a].append(b);adjacent[b].append(a)
    left=set(range(len(adjacent)));islands=[]
    while left:
        queue=[left.pop()];part=queue.copy()
        while queue:
            for i in adjacent[queue.pop()]:
                if i in left:left.remove(i);queue.append(i);part.append(i)
        islands.append(part)
    return adjacent,sorted(islands,key=len,reverse=True)
def weights(p,body):
    x,y,z=p
    if not body:return {"skull":1}
    rib=1-ramp(-.02,.44,y)
    result=blend({"loin":1},{"ribs":1},rib)
    neck=1-ramp(-.385,-.12,y)
    head=1-ramp(-.515,-.378,y)
    result=blend(blend(result,{"neck":1},neck),{"skull":1},head)
    jaw=(1-ramp(-.70,-.54,y))*(1-ramp(.871,.931,z))*.58
    result=blend(result,{"jaw":1},jaw)
    tail=[]
    for i,(a,b) in enumerate(zip(TAIL,TAIL[1:])):
        a,b=Vector(a),Vector(b);axis=b-a;t=max(0,min(1,(p-a).dot(axis)/axis.length_squared))
        tail.append(((p-a-axis*t).length,i+t))
    distance,t=min(tail)
    use_tail=ramp(.579,.686,y)*(1-ramp(.055,.12,abs(x)))*(1-ramp(.071,.115,distance))
    start=max(0,min(3,int(t-.5)));fraction=smooth(t-.5-start)
    result=blend(result,blend({f"tail{start}":1},{f"tail{min(3,start+1)}":1},fraction),use_tail)
    front=y<.22;chain=FRONT if front else HIND;leg=("F" if front else "H")+("L" if x<0 else "R")
    hip,knee,hock,foot=chain[:4]
    limb={leg+"_upper":1}
    for joint,width,key in [(knee[2],.072,"lower"),(hock[2],.058,"cannon"),(foot[2]+.010,.04,"foot")]:
        limb=blend(limb,{leg+"_"+key:1},1-ramp(joint-width,joint+width,z))
    cy=foot[1]+(hock[1]-foot[1])*ramp(foot[2],hock[2],z)
    cy+=(knee[1]-hock[1])*ramp(hock[2],knee[2],z)
    cy+=(hip[1]-knee[1])*ramp(knee[2],hip[2],z)
    long=1-ramp(.115,.235,abs(y-cy))
    side=ramp(.063,.158,abs(x))
    lower=1-ramp(knee[2]-.06,knee[2]+.04,z)
    upper=(1-ramp(knee[2]+.01,hip[2]+.025,z))*side
    amount=max(lower*ramp(.061,.113,abs(x)),upper)*long
    return blend(result,limb,amount)


def install(source):
    dst=bpy.data.objects["hyena"];rig=bpy.data.objects[dst["rig"]]
    names=[b.name for b in rig.data.bones]
    meshcols=list(dst.users_collection);rigcols=list(rig.users_collection)
    for action in list(bpy.data.actions):
        if action.name.startswith(rig.name+" / "):bpy.data.actions.remove(action,do_unlink=True)
    oldmesh=dst.data;oldarm=rig.data
    bpy.data.objects.remove(dst,do_unlink=True);bpy.data.objects.remove(rig,do_unlink=True)
    if not oldmesh.users:bpy.data.meshes.remove(oldmesh)
    if not oldarm.users:bpy.data.armatures.remove(oldarm)
    with bpy.data.libraries.load(str(source),link=False) as (src,req):
        req.objects=["Hyena textured source"]
    obj,=req.objects
    obj.name="hyena";obj.data.name="hyena"
    for col in meshcols:col.objects.link(obj)
    mesh=obj.data;mesh.calc_loop_triangles()
    assert len(mesh.loop_triangles)==2960 and mesh.uv_layers.active
    reshape_hind_legs(mesh)
    for mat in mesh.materials:
        assert mat.get("atlas_tile")=="hyena"
        for node in mat.node_tree.nodes:
            if node.type=="TEX_IMAGE":
                assert node.image.packed_file
                node.image.filepath="//../models/wildlife/hyena.png"
    def game(p):return Vector((p[0],p[2],-p[1]))*SCALE
    fit={"body":list(map(game,BODY)),"tail":list(map(game,TAIL)),"legs":{}}
    for label in ("FL","FR","HL","HR"):
        pts=FRONT if label[0]=="F" else HIND;sign=-1 if label[1]=="L" else 1
        values=[game((sign*x,y,z)) for x,y,z in pts]
        fit["legs"][label]=(values[:-1],values[-1])
    bpy.ops.object.select_all(action="DESELECT")
    rig,legs,_=skeleton("hyena",fit=fit)
    assert [b.name for b in rig.data.bones]==names
    for col in list(rig.users_collection):col.objects.unlink(rig)
    for col in rigcols:col.objects.link(rig)
    # Place the jaw hinge at the actual mandibular root.
    bpy.context.view_layer.objects.active=rig;rig.select_set(True)
    bpy.ops.object.mode_set(mode="EDIT")
    rig.data.edit_bones["jaw"].head=Vector((0,-.535,.952))*SCALE
    rig.data.edit_bones["jaw"].tail=Vector((0,-.732,.861))*SCALE
    bpy.ops.object.mode_set(mode="OBJECT");rig.select_set(False)
    groups={name:obj.vertex_groups.new(name=name) for name in names}
    adjacent,islands=topology(mesh);body=set(islands[0])
    skin=[weights(v.co,v.index in body) for v in mesh.vertices]
    for step in range(3):
        dest=skin.copy()
        for i in body:
            p=mesh.vertices[i].co
            if p.z<.13 or p.y<-.48:continue
            neighborhood=adjacent[i];sums={}
            for j in neighborhood:
                for name,w in skin[j].items():sums[name]=sums.get(name,0)+w/len(neighborhood)
            dest[i]=blend(skin[i],sums,.28)
        skin=dest
    for v in mesh.vertices:
        best=sorted(((k,w) for k,w in skin[v.index].items() if w>1/255),key=lambda p:-p[1])[:4]
        total=sum(w for _,w in best)
        for key,w in best:groups[key].add([v.index],w/total,"REPLACE")
        v.co*=SCALE
    mod=obj.modifiers.new("Armature","ARMATURE");mod.object=rig
    obj["asset"]="hyena";obj["rig"]=rig.name;obj["lod_ratios"]=[1.,.58,.30]
    spec=list(SPEC["hyena"]);front,hind,head=fit["body"]
    spec[:4]=front.y,hind.y,front.z,hind.z;spec[6]=head
    gait=json.loads((root/"assets/models/gaits.json").read_text())["hyena"]
    animate("hyena",rig,legs,spec,gait,plant_feet=True,hind_profile=(17,100))
    rig.animation_data.action=None
    for bone in rig.pose.bones:
        bone.matrix_basis.identity()
    print("HYENA_RIGGED",len(mesh.loop_triangles),len(names),flush=True)

if __name__=="__main__":
    source,output=map(Path,sys.argv[sys.argv.index("--")+1:])
    flags=[(c,c.hide_viewport) for c in bpy.data.collections]
    for c,_ in flags:c.hide_viewport=False
    install(source)
    for c,hidden in flags:c.hide_viewport=hidden
    bpy.context.preferences.filepaths.save_version=0
    bpy.ops.wm.save_as_mainfile(filepath=str(output),compress=True)
