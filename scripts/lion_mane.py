"""Shape the skinned lion collar from the approved hanging-mane reference."""
import bpy
import bmesh
import numpy as np
from golden_meshes import array, smooth, mix


def sculpt(obj):
    mesh = obj.data
    remove_locks(mesh)
    rest = mesh.attributes.get("Golden rest")
    p = array(rest.data, "vector", 3) if rest else array(mesh.vertices, "co", 3)
    for group in obj.vertex_groups:
        if mesh.attributes.get("Mane bind "+group.name) is None:
            values = np.array([next((g.weight for g in v.groups if g.group==group.index),0.)
                               for v in mesh.vertices],dtype=np.float32)
            attr = mesh.attributes.new("Mane bind "+group.name,"FLOAT","POINT")
            attr.data.foreach_set("value",values)
    weights = np.stack([
        array(mesh.attributes["Mane bind "+g.name].data,"value",1)[:,0]
        for g in obj.vertex_groups],axis=1)
    trunk = np.array([g.name in ("neck","ribs","skull","jaw","loin")
                      for g in obj.vertex_groups])
    totals = (weights*trunk).sum(axis=1)
    x, y, z = p[:, 0], p[:, 2], -p[:, 1]
    # Protect the face, ears, leg joints and paws. The continuous neck skin
    # retains its connectivity and the action rig retains its original keys.
    mask = smooth(.24, .57, z)*(1-smooth(1.26, 1.58, z))*smooth(.78, 1.11, y)
    ears = smooth(1.15,1.38,z)*smooth(2.01,2.19,y)
    mask *= 1-ears
    mask *= smooth(.60,.995,totals)
    edges = np.array([tuple(e.vertices) for e in mesh.edges])
    src = np.concatenate((edges[:,0],edges[:,1]))
    dst = np.concatenate((edges[:,1],edges[:,0]))
    degree = np.maximum(1,np.bincount(src,minlength=len(p)))[:,None]
    q = p.copy()
    for _ in range(42):
        total = np.zeros_like(q)
        np.add.at(total,src,q[dst])
        q += (total/degree-q)*(.57*mask[:,None])
    # The cheek mantle narrows toward the chest, with a lower, pointed bib.
    low = 1-smooth(.82,1.65,y)
    chest = smooth(.77,1.12,z)*mask
    taper = 1-smooth(.03,.43,np.abs(x))
    q[:,2] -= (.16+.39*taper)*chest*low
    q[:,0] *= 1-.12*mask*low
    # Backward sweep of the shoulder mantle, keeping the top of the skull low.
    q[:,1] += .13*mask*(1-smooth(.60,1.09,z))*smooth(1.15,1.8,y)
    q[:,2] -= .055*mask*smooth(1.9,2.2,y)
    # A handful of long channels, not stacked round lobes.
    angle = np.arctan2(x+.025, z-.80)
    flow = np.cos(7*angle+.36*np.sin(3*angle)+.25*y)
    side = mask*smooth(.20,.47,np.abs(x))
    q[:,0] += np.sign(x)*.024*side*flow
    q[:,2] -= .16*side*low*(.5+.5*flow)**2
    mesh.vertices.foreach_set("co",q.ravel())
    # Spread the shoulder transition along the connected skin, including the
    # coarse LOD, so the alternating forelegs cannot pull a sharp chest seam.
    transition = smooth(.38,.62,y)*(1-smooth(.98,1.16,y))*smooth(.35,.70,z)
    for _ in range(12):
        total = np.zeros_like(weights)
        np.add.at(total,src,weights[dst])
        weights += (total/degree-weights)*(.48*transition[:,None])
    ids = list(range(len(p)))
    for group in obj.vertex_groups:
        group.remove(ids)
        for i in np.flatnonzero(weights[:,group.index]>.0001):
            group.add([int(i)],float(weights[i,group.index]),"REPLACE")
    idx = np.array([l.vertex_index for l in mesh.loops])
    color = mesh.color_attributes.get("Golden paint")
    if color is None:
        color=mesh.color_attributes.new("Golden paint","BYTE_COLOR","CORNER")
    original = mesh.color_attributes.get("Mane pigment base")
    if original is None:
        source = array(color.data,"color_srgb",4)
        original = mesh.color_attributes.new("Mane pigment base","BYTE_COLOR","CORNER")
        original.data.foreach_set("color_srgb",source.ravel())
    pigment = array(original.data,"color_srgb",4)
    height = smooth(.67,2.30,q[idx,2])
    warm = np.clip(.18+.50*height+.16*np.cos(angle[idx]-.6),0,1)
    mane = mix(np.array([69,39,27]), [164,94,45],warm)
    # Subtle uninterrupted pigment planes following the long locks.
    mane *= (1+.035*flow[idx,None])
    blend=mask[idx]
    pigment[:,:3] = mix(pigment[:,:3],mane/255,blend*.97)
    mesh.color_attributes["Golden paint"].data.foreach_set("color_srgb",pigment.ravel())
    uv = mesh.uv_layers.active
    uvdata=array(uv.data,"uv",2)
    for face in mesh.polygons:
        sl=slice(face.loop_start,face.loop_start+face.loop_total)
        if np.mean(blend[sl])>.32:
            u=np.clip(.5+.47*np.sin(angle[idx[sl]]),0,1)
            v=np.clip((q[idx[sl],2]-.50)/1.82,0,1)
            uvdata[sl,0]=(268+232*u)/2048
            uvdata[sl,1]=1-(12+232*(1-v))/1024
    uv.data.foreach_set("uv",uvdata.ravel())
    obj["mane_design"]="Natural hanging mantle, tapered chest bib and ten downward locks"
    obj["mane_reference"]="assets/art/lion-natural-falling-mane.jpg"
    mesh.update()
    add_locks(obj)


def remove_locks(mesh):
    """Keep each procedural pass based on the authored connected skin."""
    if mesh.attributes.get("Mane lock"):
        bm = bmesh.new()
        bm.from_mesh(mesh)
        tag = bm.verts.layers.float["Mane lock"]
        bmesh.ops.delete(bm, geom=[v for v in bm.verts if v[tag] > .5], context="VERTS")
        bm.to_mesh(mesh)
        bm.free()


def add_locks(obj):
    """Closed, broad locks taper along gravity; their roots sit inside the mantle."""
    mesh = obj.data
    bm = bmesh.new()
    bm.from_mesh(mesh)
    tag = bm.verts.layers.float.get("Mane lock") or bm.verts.layers.float.new("Mane lock")
    deform = bm.verts.layers.deform.verify()
    uv = bm.loops.layers.uv.active
    colors = bm.loops.layers.color["Golden paint"]
    neck = obj.vertex_groups["neck"].index
    skull = obj.vertex_groups["skull"].index
    new_faces = []
    # Long cheek curtains, short shoulder tips, and two central chest locks.
    locks = []
    for sign in (-1, 1):
        for z, top, bottom, width in (
                (1.20, 1.97, .78, .16), (.99, 1.89, .61, .18),
                (.74, 1.79, .70, .17), (.48, 1.62, .85, .14)):
            locks.append((sign*.25, z, top, bottom+.035*sign,
                          width, sign*.43, sign*.41, -.04, .20))
    for x, bottom in ((-.17,.55),(.12,.63)):
        locks.append((x,1.16,1.48,bottom,.17,x,x*.70,.23,.32))
    for number,(rx,rz,top,bottom,width,mx,tx,sweep,head) in enumerate(locks):
        rings=[]
        for t, scale in ((0.,.48),(.27,1.),(.64,.67),(.88,.29),(.999,.012)):
            x = np.interp(t,[0.,.60,1.],[rx,mx,tx])
            z = rz+sweep*t
            y = top+(bottom-top)*t
            ring=[]
            for j in range(6):
                a = 2*np.pi*j/6
                # Tangent width follows the collar; thin depth avoids puff.
                front = number>=8
                dx = width*scale*np.cos(a) if front else .052*scale*np.sin(a)
                dz = .052*scale*np.sin(a) if front else width*scale*np.cos(a)
                v=bm.verts.new((x+dx,-z-dz,y))
                v[tag]=1.
                v[deform][neck]=1-head
                v[deform][skull]=head
                ring.append(v)
            rings.append(ring)
        faces=[bm.faces.new(tuple(reversed(rings[0])))]
        for a,b in zip(rings,rings[1:]):
            for j in range(6):
                n=(j+1)%6
                faces.append(bm.faces.new((a[j],a[n],b[n],b[j])))
        faces.append(bm.faces.new(rings[-1]))
        for f in faces:
            f.smooth=True
            for loop in f.loops:
                t=np.clip((top-loop.vert.co.z)/(top-bottom),0,1)
                height = smooth(.67,2.30,loop.vert.co.z)
                warm = np.clip(.18+.50*height+.16*np.cos(number*.24-.6),0,1)
                pigment=mix(np.array([69,39,27]),[164,94,45],warm)
                srgb=tuple(np.clip(pigment/255,0,1))+(1.,)
                loop[colors]=srgb
                loop[uv].uv=((268+232*(.25+.05*number))/2048,
                             1-(12+232*t)/1024)
        new_faces.extend(faces)
    bmesh.ops.recalc_face_normals(bm,faces=new_faces)
    bm.to_mesh(mesh)
    bm.free()
    mesh.update()


def apply(root):
    sculpt(bpy.data.objects["lion"])
    image=bpy.data.images.get("materials.png")
    if image:
        image.filepath="//../models/materials.png"
        data=(root/"assets/models/materials.png").read_bytes()
        image.pack(data=data,data_len=len(data))
    bpy.context.preferences.filepaths.save_version=0
    bpy.ops.wm.save_as_mainfile(filepath=str(root/"assets/blender/savanna.blend"))
