"""Lion surface, color and rig fitted to measured CC0 sculpt landmarks."""
import math
from pathlib import Path

import bpy
import bmesh
import numpy as np
from mathutils import Matrix, Vector as V
from mathutils.bvhtree import BVHTree
from mathutils.kdtree import KDTree
from quadrupeds import SPEC, mix, skeleton

# Coordinates are metres in the sculpt's aligned space: x across, y up,
# z forward. The planes come from the model's side/front/top rest views.
LEGS = {
    "FL": [(-.18,1.21,.75),(-.194,.62,.685),(-.22,.186,.651),(-.30,.071,.540),(-.30,.038,.602)],
    "FR": [(.16,1.23,.76),(.13,.64,.661),(.097,.176,.713),(.13,.070,.748),(.13,.039,.815)],
    "HL": [(-.188,1.07,-.764),(-.186,.699,-.546),(-.201,.277,-.706),(-.172,.070,-.773),(-.172,.041,-.689)],
    "HR": [(.135,1.05,-.713),(.149,.68,-.516),(.118,.244,-.653),(.12,.068,-.689),(.12,.039,-.615)],
}
TAIL = [(-.069,1.11,-.971),(-.105,.90,-1.11),(-.081,.605,-1.23),
        (-.033,.441,-1.386),(.043,.384,-1.566)]
TAIL_CENTERS = [(a[2]+b[2])*.5 for a,b in zip(TAIL,TAIL[1:])]
YAW = .5072998964083917
HEIGHT_ORIGIN = .0004
SCALE = 1.32


def smooth(a, b, x):
    t=max(0.,min(1.,(x-a)/(b-a)))
    return t*t*(3-2*t)


def fitted(p):
    x,y,z=p
    # Keep adult shoulder width readable, with a small increase at the wrist
    # and forehead. Lower mid-neck volume extends into the chest ruff.
    width=1.+.105*smooth(.25,.7,z)*smooth(.38,.92,y)
    tm=smooth(.31,.74,z)*(1-smooth(.98,1.24,z))
    chest=tm*smooth(.54,.67,y)*(1-smooth(.86,1.18,y))
    # The source is gazing off-axis. Straighten the skull in the neutral
    # rig pose, tapering the rotation through the neck and mane.
    yaw=.54*smooth(.63,1.08,z)*smooth(.77,1.16,y)
    dx,dz=x+.043,z-.735
    x=-.043+dx*math.cos(yaw)-dz*math.sin(yaw)
    z=.735+dx*math.sin(yaw)+dz*math.cos(yaw)
    return V(((x+.044)*width*SCALE,(y-HEIGHT_ORIGIN-.072*chest)*SCALE,(z-.035)*SCALE))


def leg_weights(p, label, points):
    _, y, _ = p
    heights=[v[1] for v in points]
    names=[label+s for s in ("_upper","_lower","_cannon","_foot")]
    for i in (1,2,3):
        h=heights[i]
        band=(.145,.106,.063)[i-1]
        if y>=h-band:
            t=smooth(h-band,h+band,y)
            return names[i-1],names[i],t
    return names[3],None,1.


def skin(p):
    x,y,z=p
    tail=smooth(-.98,TAIL_CENTERS[0],z)
    if tail>0:
        if z>=TAIL_CENTERS[0]:
            return [("tail0",tail),("loin",1-tail)]
        for k in range(3):
            if z>=TAIL_CENTERS[k+1]:
                t=smooth(TAIL_CENTERS[k+1],TAIL_CENTERS[k],z)
                return [(f"tail{k}",t),(f"tail{k+1}",1-t)]
        return [("tail3",1.)]
    if y<.40:
        # Below the chest, each connected leg cross section must follow a
        # single limb; the heel and toe share that label across the sole.
        label=("F" if z>.04 else "H")+("L" if x<-.065 else "R")
        a,b,w=leg_weights(p,label,LEGS[label])
        return [(a,w),(b,1-w)]
    neck=smooth(.32,1.05,z)
    loin=1-smooth(-.82,.22,z)
    skull=smooth(.99,1.29,z)*smooth(.87,1.13,y)
    jaw=.85*smooth(1.10,1.29,z)*(1-smooth(1.00,1.11,y))*(1-smooth(.18,.29,abs(x)))
    body=[("jaw",jaw),("skull",skull*(1-jaw)),
          ("neck",neck*(1-skull)*(1-jaw)),("loin",loin),("ribs",1-neck-loin)]
    if y<1.04:
        strengths=[]
        for label,pts in LEGS.items():
            values=list(reversed(pts))
            dx=np.interp(y,[v[1] for v in values],[v[0] for v in values])
            dz=np.interp(y,[v[1] for v in values],[v[2] for v in values])
            front=label.startswith("F")
            # A limb can only own skin around its own shoulder or hip.
            # In particular, the low edge of the mane sits at elbow height
            # but belongs to the neck, even when its x matches a hind leg.
            axial=smooth(.12,.31,z) if front else 1-smooth(-.38,-.18,z)
            side=smooth(-.065,-.143,x) if label.endswith("L") else smooth(-.065,.02,x)
            # Match limb cross sections, not a rectangular cut through the
            # chest. Near the armhole blend into ribs/loin; the median bib
            # stays attached to the neck as the two forelimbs alternate.
            low=smooth(.32,.65,y)
            spanx=.106+.068*low
            spanz=.125+.106*low
            d=math.hypot((x-dx)/spanx,(z-dz)/spanz)
            fit=(1-smooth(.58,1.72,d))*axial*side
            low_leg=(1-smooth(.40,.51,y)) if front else (1-smooth(.53,.76,y))*axial
            owns_paw=(z>.04)==front and (x<-.065)==label.endswith("L")
            leg=low_leg*owns_paw+(1-low_leg)*fit*(1-smooth(.63,1.02,y))
            strengths.append((leg,label))
        limb,label=max(strengths)
        a,b,w=leg_weights(p,label,LEGS[label])
        return [(a,w*limb),(b,(1-w)*limb)]+[(bone,w*(1-limb)) for bone,w in body]
    return body


def smooth_joints(b, mesh, positions):
    """Spread shoulder and hip weights along the connected skin."""
    neighbors=[[] for _ in positions]
    for edge in mesh.edges:
        i,j=edge.vertices
        distance=math.dist(positions[i],positions[j])
        w=1/(.035+distance)
        neighbors[i].append((j,w))
        neighbors[j].append((i,w))
    blend=[.68*smooth(.33,.45,y)*(1-smooth(.99,1.14,y))*smooth(-1.07,-.99,z)
           for x,y,z in positions]
    for _ in range(5):
        fitted=[]
        for i,weights in enumerate(b.weights):
            t=blend[i]
            if not t or not neighbors[i]:
                fitted.append(weights)
                continue
            mixed={bone:w*(1-t) for bone,w in weights}
            norm=t/sum(w for _,w in neighbors[i])
            for j,w in neighbors[i]:
                for bone,v in b.weights[j]:
                    mixed[bone]=mixed.get(bone,0.)+norm*w*v
            fitted.append([(bone,w) for bone,w in mixed.items() if w>.0001])
        b.weights=fitted


def eyes(b):
    """Fit eyelids and amber irises to the reconstructed skull surface."""
    surface=[V((p[0],p[2],-p[1])) for p in b.vertices]
    tree=BVHTree.FromPolygons(surface,b.faces)
    count=24
    for side,cx,cy in ((-1,-.229,1.807),(1,.147,1.847)):
        rings=[]
        for scale,depth,col in ((1.22,.003,0x9e703c),(1.,.007,0x4b3420),
                                (.86,.009,0x352b23),(.68,.013,0xb57d36),
                                (.34,.016,0x251f19)):
            ring=[]
            for i in range(count):
                a=math.tau*i/count
                u,v=math.cos(a),math.sin(a)
                x=cx+scale*u*.062
                y=cy+scale*(v*.026*(1-.24*abs(u))+u*.007*side)
                p,_,idx,_=tree.ray_cast(V((x,y,2.45)),V((0,0,-1)))
                if p is None:
                    raise RuntimeError("Lion eyelid outside the fitted skull")
                p.z+=depth
                nearest=min(b.faces[idx],key=lambda i:(surface[i]-p).length_squared)
                shade=mix(col,0xe1ac55,.30*max(0,-v)) if scale==.68 else col
                ring.append(b.vertex(p,shade))
                b.weights[-1]=b.weights[nearest][:]
            rings.append(ring)
        for outer,inner in zip(rings,rings[1:]):
            for i in range(count):
                j=(i+1)%count
                b.front_faces.append(len(b.faces))
                b.face(outer[i],outer[j],inner[j],inner[i])
        b.front_faces.append(len(b.faces))
        b.face(*rings[-1])


def create(root, Builder, bones, animate, gait):
    source=Path(root)/"references/open-models/source/grab3d-lion-light.glb"
    before=set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(source))
    imported=set(bpy.data.objects)-before
    obj,=tuple(o for o in imported if o.type=="MESH")
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active=obj
    mat=obj.data.materials[0]
    node=next(n for n in mat.node_tree.nodes if n.type=="BSDF_PRINCIPLED")
    albedo=node.inputs["Base Color"].links[0].from_node.image
    pixels=np.empty(len(albedo.pixels),dtype=np.float32)
    albedo.pixels.foreach_get(pixels)
    width,height=tuple(albedo.size)
    pixels=pixels.reshape(height,width,4)
    alignment=Matrix.Rotation(YAW,4,"Z") @ obj.matrix_world
    mesh=obj.data
    # Sample the source pigment before building a continuous surface. Mesh
    # density is reserved for contour and articulation, not for UV seams.
    tex=np.empty(len(mesh.loops)*2,dtype=np.float32)
    mesh.uv_layers.active.data.foreach_get("uv",tex)
    u,v=tex.reshape(-1,2).T
    ix=np.clip(np.rint(u*(width-1)),0,width-1).astype(np.int32)
    iy=np.clip(np.rint(v*(height-1)),0,height-1).astype(np.int32)
    vertex_ids=np.empty(len(mesh.loops),dtype=np.int32)
    mesh.loops.foreach_get("vertex_index",vertex_ids)
    rgb=np.zeros((len(mesh.vertices),3),np.float32)
    counts=np.bincount(vertex_ids,minlength=len(mesh.vertices))
    np.add.at(rgb,vertex_ids,pixels[iy,ix,:3])
    rgb/=np.maximum(1,counts[:,None])
    pigment=KDTree(len(mesh.vertices))
    for vert in mesh.vertices:
        pigment.insert(vert.co,vert.index)
    pigment.balance()
    # glTF splits vertices at normals/UVs. Weld and voxelize the source
    # before simplifying: the lion must remain opaque at every LOD.
    bm=bmesh.new()
    bm.from_mesh(mesh)
    bmesh.ops.remove_doubles(bm,verts=list(bm.verts),dist=.00011)
    bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces))
    bm.to_mesh(mesh)
    bm.free()
    remesh=obj.modifiers.new("Continuous muscle and mane","REMESH")
    remesh.mode="VOXEL"
    remesh.voxel_size=.008
    bpy.ops.object.modifier_apply(modifier=remesh.name)
    smooth_mesh=obj.modifiers.new("Surface polish","SMOOTH")
    smooth_mesh.factor=.44
    smooth_mesh.iterations=2
    bpy.ops.object.modifier_apply(modifier=smooth_mesh.name)
    obj.data.calc_loop_triangles()
    decimate=obj.modifiers.new("Silhouette topology","DECIMATE")
    decimate.ratio=9600/len(obj.data.loop_triangles)
    bpy.ops.object.modifier_apply(modifier=decimate.name)
    mesh=obj.data
    bm=bmesh.new()
    bm.from_mesh(mesh)
    assert not any(e.is_boundary for e in bm.edges),"Open lion surface after reconstruction"
    bm.free()
    b=Builder()
    positions=[]
    for v in mesh.vertices:
        nearest=pigment.find_n(v.co,4)
        scales=np.array([1/(.001+d)**2 for _,_,d in nearest])
        r,g,blue=np.average(np.array([rgb[i] for _,i,_ in nearest]),axis=0,weights=scales)
        p=alignment @ v.co
        pos=(p.x,p.z,-p.y)
        positions.append(pos)
        # Dark backs and pale bellies are low-frequency reads at handheld
        # size. Preserve cheek and muzzle contrast from the source pigment.
        col=sum(round(max(0,min(1,float(k)))*255)<<q for q,k in zip((16,8,0),(r,g,blue)))
        x,y,z=pos
        trunk=(1-smooth(.2,.53,z))*smooth(-1.01,-.80,z)
        pale=smooth(.59,.73,y)*(1-smooth(.86,1.02,y))*trunk
        dorsal=smooth(1.03,1.24,y)*trunk
        col=mix(col,0xe9cd9b,.44*pale)
        col=mix(col,0x82532e,.22*dorsal)
        if .37<z<1.07 and y>.69:
            col=mix(col,0x6f4228,.26*(1-smooth(.85,1.50,y)))
        b.vertex(fitted(pos),col)
        b.weights[-1]=[(bone,w) for bone,w in skin(pos) if bone and w>.0001]
    smooth_joints(b,mesh,positions)
    for f in mesh.polygons:
        b.face(*f.vertices)
    eyes(b)
    for source_obj in imported:
        bpy.data.objects.remove(source_obj,do_unlink=True)
    fit={
        "body":tuple(fitted(p) for p in ((-.04,1.235,.49),(-.039,1.14,-.73),(-.035,1.34,1.01))),
        "legs":{name:([fitted(v) for v in points[:-1]],fitted(points[-1])) for name,points in LEGS.items()},
        "tail":[fitted(p) for p in TAIL],
    }
    rig,legs,_=skeleton("lion",fit)
    out=b.object("lion",rig)
    out["surface_color"]=True
    out["coat"]=True
    out["lod_ratios"]=[1.,.46,.22]
    out["source"]="Grab3D Lion light · CC0 1.0"
    out["source_url"]="https://grab3d.com/models/animals/lion/"
    animate("lion",rig,legs,SPEC["lion"],gait)
    _,_,fr,rr,w,_,head,*_=SPEC["lion"]
    bones("lion",fit["body"][0].y,(fr-rr)*.66,w,head,
          [(j[0],j[1],j[3],p[0],p[1],p[3],f,s) for f,s,p,t,j in legs])
