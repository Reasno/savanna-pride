"""Bake the generated six-cell color sheet onto the animated prey.

Run in Blender: blender -b input.blend --python-exit-code 1 \
  -P scripts/bake-prey-coats.py -- sheet.jpg project output.blend
To update an authored elephant UV map:
  blender -b assets/blender/savanna.blend --python-exit-code 1 \
    -P scripts/bake-prey-coats.py -- --elephant assets/art/elephant-hide-generated.jpg . assets/blender/savanna.blend
"""
import sys
from pathlib import Path
import zlib
import struct

import bpy
import numpy as np

sys.path.insert(0,str(Path(__file__).resolve().parent))
from prey_atlas import PREY
from quadrupeds import SPEC

SWATCHES = {
    "gazelle": (16, 16, 824, 688), "zebra": (884, 16, 1672, 690),
    "warthog": (1732, 16, 2544, 690), "buffalo": (16, 752, 824, 1424),
    "giraffe": (884, 752, 1672, 1424),
}
PALETTES = {
    "gazelle": [189, 141, 81], "zebra": [214, 199, 171],
    "warthog": [137, 111, 89], "buffalo": [88, 73, 59],
    "giraffe": [175, 129, 76], "elephant": [145, 137, 122],
}


def smooth(lo, hi, x):
    t = np.clip((x-lo)/(hi-lo), 0, 1)
    return t*t*(3-2*t)


def mix(a, b, t):
    a,b = np.asarray(a),np.asarray(b)
    return a+(b-a)*np.asarray(t)[...,None]


def sample(image, u, v):
    # v is bottom-up, as in Blender UV maps.
    h,w = image.shape[:2]
    x,y = np.clip(u*(w-1),0,w-1),np.clip(v*(h-1),0,h-1)
    i,j = x.astype(int),y.astype(int)
    a = np.minimum(w-1,i+1)
    b = np.minimum(h-1,j+1)
    return mix(mix(image[j,i],image[j,a],x-i),
               mix(image[b,i],image[b,a],x-i),y-j)


def reflect(value):
    return 1-np.abs((value % 2)-1)


def luma(color):
    return np.dot(color, [.2126,.7152,.0722])


def box_average(image, radius):
    # Softens hair and strong crease edges before shrinking to handheld scale.
    image = np.pad(image,((radius,radius),(radius,radius),(0,0)),mode="edge")
    n = 2*radius+1
    accum = np.pad(image.cumsum(0,dtype=np.float64).cumsum(1,dtype=np.float64),
                   ((1,0),(1,0),(0,0)))
    return (accum[n:,n:]-accum[:-n,n:]-accum[n:,:-n]+accum[:-n,:-n])/(n*n)


def image_pixels(image):
    w,h = image.size
    pixels = np.empty(w*h*4,dtype=np.float32)
    image.pixels.foreach_get(pixels)
    # Blender file image pixel access yields encoded values for 8-bit images.
    return pixels.reshape(h,w,4)[:,:,:3]


def swatch_pixels(image):
    pixels = image_pixels(image)*255
    w,h = image.size
    assert (w,h)==(2560,1440),(w,h)
    return {k:box_average(pixels[h-y1:h-y0,x0:x1],3)
            for k,(x0,y0,x1,y1) in SWATCHES.items()}


def coat(name, source, mean, xyz, normals, original):
    x,y,z = xyz.T
    height = SPEC[name][0]
    body,forward = z/height,-y/height
    nx,ny,nz = np.abs(normals.T)
    volume = np.power(np.stack((nx,ny,nz),1),3)
    volume /= np.maximum(volume.sum(1,keepdims=True),1e-8)
    freq = 1.05
    if name=="zebra":
        # Bands sweep over shoulder and flank; on legs turn the same
        # source stripes into cross-bands instead of projecting down the limb.
        flank = .54+y*.52+.085*np.sin((z-1.16)*4.8)+.20*np.abs(x)
        legs = .13+z*.97+.18*y+.20*np.abs(x)
        upper = smooth(.50,.65,body)
        skull = smooth(.60,.78,forward)*smooth(.91,1.19,body)
        flank += skull*(.27*np.abs(x)-.11*z)
        v = reflect(.24+.67*z+.22*x)
        # Blend pigments at the hip and elbow. Blending coordinates would
        # squeeze several stripe periods into the transition in one step.
        raw = mix(sample(source,reflect(legs),v),sample(source,reflect(flank),v),upper)
        light = smooth(44,195,luma(raw))
        color = mix([48,42,37],[228,218,195],light)
        color += np.clip(luma(raw)-(31+194*light),-18,18)[:,None]*.20
        muzzle = smooth(.72,.83,forward)*smooth(1.14,.86,body)
        color = mix(color,[115,99,83],muzzle*.88)
        return mix(color,original,smooth(.72,.95,nz)*(normals[:,2]<0)*upper*.52)
    if name=="giraffe":
        # One continuous position field carries the generated reticulation
        # around the shoulders and keeps the same patch across UV seams.
        u = .22 + .66*y + .32*np.abs(x) + .17*z
        v = .16 + z*.71 + .10*np.sin(y*3)
        raw = sample(source,reflect(u),reflect(v))
        light = smooth(123,203,luma(raw))
        color = mix([129,83,43],[230,199,147],light)
        color += np.clip(luma(raw)-(85+128*light),-22,22)[:,None]*.26
        head = smooth(1.78,1.94,body)
        color = mix(color,[168,125,78],head*.78)
        return mix(color,[181,150,104],smooth(.17,.04,body)*.81)
    if name=="gazelle":
        base = sample(source,reflect(.23+y*.5+.10*np.abs(x)), np.clip(.58+z*.19,.65,.96))
        gold = mix(original,base,.52)
        # The source's dark stripe and cream patch follow the lower flank.
        flank_y = height*(.69-.088*y+.031*np.sin(y*7))
        torso = smooth(.63,.20,np.abs(forward))*smooth(.07,.20,np.abs(x))
        stripe = (1-smooth(.057,.097,np.abs(z-flank_y)))*torso
        pigment = sample(source,reflect(.52+y*.49),np.full_like(z,.22))
        cream = sample(source,reflect(.51+y*.34),np.full_like(z,.028))
        belly = smooth(flank_y+.01,flank_y-.12,z)*smooth(.38,.62,body)
        belly *= np.maximum(torso,(normals[:,2]<0)*smooth(.15,.64,nz))
        throat = smooth(.69,1.05,body)*smooth(1.29,1.06,body)*smooth(.23,.54,-normals[:,1])
        face = smooth(1.20,1.39,body)*smooth(.38,.58,forward)
        eye_bar = face*smooth(.04,.095,np.abs(x))*smooth(1.32,1.44,body)
        gold = mix(gold,mix([231,211,169],cream,.47),np.maximum(belly,throat)*.91)
        gold = mix(gold,mix([75,52,33],pigment,.46),stripe*.94)
        gold = mix(gold,[208,170,111],face*.50)
        return mix(gold,[125,87,51],eye_bar*.64)

    strength = {"warthog":.55,"buffalo":.58}[name]
    projected = (
        sample(source,reflect(y*freq+.27),reflect(z*freq+.13))*volume[:,0,None]
        + sample(source,reflect(x*freq+.54),reflect(z*freq+.32))*volume[:,1,None]
        + sample(source,reflect(x*freq+.41),reflect(y*freq+.72))*volume[:,2,None]
    )
    delta = projected - mean
    color = mix(original,PALETTES[name],.53) + np.clip(delta,-59,59)*strength
    if name=="buffalo":
        color = mix(color,[119,102,81],smooth(.48,.76,forward)*smooth(.66,.46,body)*.47)
    return color


def write_png(path, pixels):
    arr=np.ascontiguousarray(pixels[::-1],dtype=np.uint8)
    h,w=arr.shape[:2]
    def chunk(tag,data):
        return struct.pack(">I",len(data))+tag+data+struct.pack(">I",zlib.crc32(tag+data)&0xffffffff)
    path.write_bytes(b"\x89PNG\r\n\x1a\n"+
        chunk(b"IHDR",struct.pack(">2I5B",w,h,8,2,0,0,0))+
        chunk(b"sRGB",b"\x00")+
        chunk(b"IDAT",zlib.compress(b"".join(b"\x00"+row.tobytes() for row in arr),7))+
        chunk(b"IEND",b""))


def texture_material(name,path):
    material = bpy.data.materials.new("Prey coat / "+name)
    material.use_nodes=True
    material["atlas_tile"]=name
    bsdf=material.node_tree.nodes["Principled BSDF"]
    bsdf.inputs["Roughness"].default_value=.87
    image=bpy.data.images.load(str(path))
    image.pack()
    image.filepath="//../models/prey/"+path.name
    for packed in image.packed_files:
        packed.filepath=image.filepath
    node=material.node_tree.nodes.new("ShaderNodeTexImage")
    node.image=image
    node.extension="EXTEND"
    material.node_tree.links.new(node.outputs["Color"],bsdf.inputs["Base Color"])
    return material


def elephant_hide(source, mean, xyz, normals, original):
    x,y,z = xyz.T
    ear = smooth(.53,.77,np.abs(x)) * smooth(1.33,1.81,z) * smooth(-.48,-.84,y)
    trunk = smooth(-1.20,-1.42,y) * smooth(.50,.29,np.abs(x)) * smooth(1.62,1.35,z)
    leg = smooth(1.36,.92,z) * (1-trunk)
    weights = np.abs(normals)**4
    weights /= np.maximum(weights.sum(1,keepdims=True),1e-8)

    # Across the flank the creases bend around the shoulder; on the trunk and
    # limbs they run across the length of the skin as it compresses.
    def pigment(u,v):
        return luma(sample(source,reflect(u),reflect(v))-mean)

    flank_v = .16 + .83*z + .11*y*y + .09*np.sin(2.1*y)
    side = pigment(.71*y + .35, flank_v)
    front = pigment(.85*x + .62, .89*z + .27)
    back = pigment(.91*x + .31, .86*y + .48)
    skin = side*weights[:,0] + front*weights[:,1] + back*weights[:,2]
    limb_v = .32 + 1.53*z + .19*y + .33*x*x
    limb = pigment(.41 + .81*y,limb_v)*weights[:,0] + pigment(.26 + .9*x,limb_v)*(1-weights[:,0])
    trunk_v = .29 + 1.91*z + .66*y + .73*x*x
    nose = pigment(.20 + .73*y,trunk_v)*weights[:,0] + pigment(.36 + .97*x,trunk_v)*(1-weights[:,0])
    ear_detail = pigment(.34 + .80*x + .53*y, .38 + 1.17*z + .24*y)
    skin = skin*(1-leg) + limb*leg
    skin = skin*(1-trunk) + nose*trunk
    # Keep the ear membrane softer than joints and trunk, and grade all
    # projected luminance around a consistent, lightly dusted grey base.
    variation = np.clip(skin,-42,42)*(.36 + .12*trunk)*(1-ear)
    variation += np.clip(ear_detail,-36,36)*.17*ear
    dust = smooth(1.53,2.43,z)*smooth(-1.27,-.64,y)
    base = mix(original,[132,128,120],.78)
    base += dust[:,None]*[11,8,5]
    base = mix(base,[133,123,115],ear*.79)
    return base + variation[:,None]


def bake_pixels(name, mesh, source, faces, project, brush):
    colors=mesh.color_attributes["Color"]
    assert colors.domain=="POINT"
    painted=np.array([p.color_srgb[:3] for p in colors.data])*255
    positions=np.array([v.co[:] for v in mesh.vertices])
    uv=mesh.uv_layers.active.data
    mesh.calc_loop_triangles()
    normals=np.array([n.vector[:] for n in mesh.corner_normals])
    _,_,w,h=PREY[name]
    raster=np.zeros((h,w,3),dtype=np.float32)
    covered=np.zeros((h,w),dtype=bool)
    mean=source.mean((0,1))
    for t in mesh.loop_triangles:
        if t.polygon_index not in faces:
            continue
        ll=list(t.loops); vi=list(t.vertices)
        P=positions[vi]; N=normals[ll]
        C=painted[vi]
        U=(np.array([uv[i].uv[:] for i in ll])*[w,h])-.5
        lo=np.maximum(np.ceil(U.min(0)).astype(int),0)
        hi=np.minimum(np.floor(U.max(0)).astype(int),[w-1,h-1])
        if np.any(hi<lo):continue
        row,col=np.mgrid[lo[1]:hi[1]+1,lo[0]:hi[0]+1]
        x,y=col-U[0,0],row-U[0,1]
        a,b=U[1]-U[0]; c,d=U[2]-U[0]
        det=a*d-b*c
        if abs(det)<1e-10:continue
        v1=(x*d-y*c)/det
        v2=(y*a-x*b)/det
        v0=1-v1-v2
        valid=(v0>=0)&(v1>=0)&(v2>=0)
        if not valid.any():continue
        yy,xx=row[valid],col[valid]
        weights=np.stack((v0[valid],v1[valid],v2[valid]),axis=1)
        original=weights@C
        raster[yy,xx]=brush(source,mean,weights@P,weights@N,original)
        covered[yy,xx]=True

    assert covered.mean()>.12,(name,covered.mean())
    for _ in range(11):
        prev=covered.copy()
        for axis,step in ((0,1),(0,-1),(1,1),(1,-1)):
            n=np.roll(prev,step,axis)
            boundary=[slice(None)]*2
            boundary[axis]=0 if step>0 else -1
            n[tuple(boundary)]=False
            fill=n&~covered
            raster[fill]=np.roll(raster,step,axis)[fill]
            covered|=fill
    raster[~covered]=PALETTES[name]
    path=project/"assets/models/prey"/f"{name}.png"
    path.parent.mkdir(parents=True,exist_ok=True)
    write_png(path,np.round(np.clip(raster,0,255)))
    print("BAKED",name,len(faces),f"{w}x{h}",flush=True)
    return path, painted


def bake(name, source, project):
    obj=bpy.data.objects[name]
    mesh=obj.data
    assert not obj.get("prey_coat_baked"),name
    assert obj.get("form_sha") and obj.get("rig"),name
    assert [mat.name.split(".")[0] for mat in mesh.materials]==["Coat","Detail"],name
    faces = {p.index for p in mesh.polygons if p.material_index==0}
    bpy.ops.object.select_all(action="DESELECT")
    obj.hide_set(False); obj.select_set(True)
    bpy.context.view_layer.objects.active=obj
    bpy.context.scene.tool_settings.mesh_select_mode=(False,False,True)
    for v in mesh.vertices:v.select=False
    for e in mesh.edges:e.select=False
    for face in mesh.polygons:
        face.select=face.index in faces
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.uv.smart_project(angle_limit=1.27,island_margin=.018,area_weight=.19)
    bpy.ops.object.mode_set(mode="OBJECT")
    brush = elephant_hide if name=="elephant" else lambda *args: coat(name,*args)
    path, painted = bake_pixels(name,mesh,source,faces,project,brush)
    uv=mesh.uv_layers.active.data

    material=texture_material(name,path)
    mesh.materials[0] = material
    detail = mesh.materials[1]
    if not detail.use_nodes:
        detail.use_nodes=True
        node=detail.node_tree.nodes.new("ShaderNodeVertexColor")
        node.layer_name="Color"
        bsdf=detail.node_tree.nodes["Principled BSDF"]
        detail.node_tree.links.new(node.outputs["Color"],bsdf.inputs["Base Color"])
    paint=mesh.color_attributes.new(name="Golden paint",type="BYTE_COLOR",domain="CORNER")
    for p in mesh.polygons:
        if p.index in faces:
            for li in p.loop_indices:
                paint.data[li].color_srgb=(1.,1.,1.,1.)
        else:
            for li in p.loop_indices:
                uv[li].uv=(.00390625,.99609375)
                vi=mesh.loops[li].vertex_index
                paint.data[li].color_srgb=(*tuple(painted[vi]/255),1.)
    obj["prey_coat_baked"]=True


def hide_pixels(source):
    assert min(source.size)>=1024
    # Filter the generated scan before sampling the small runtime UV tile,
    # so pores do not turn into high contrast speckles.
    return box_average(image_pixels(source)*255,9)


def rebake_elephant(source, project):
    obj=bpy.data.objects["elephant"]
    assert obj.get("prey_coat_baked")
    mesh=obj.data
    slot=next(i for i, mat in enumerate(mesh.materials) if mat.get("atlas_tile")=="elephant")
    faces={p.index for p in mesh.polygons if p.material_index==slot}
    path,_=bake_pixels("elephant",mesh,hide_pixels(source),faces,project,elephant_hide)
    node=next(n for n in mesh.materials[slot].node_tree.nodes if n.type=="TEX_IMAGE")
    old_image=node.image
    image=bpy.data.images.load(str(path))
    image.pack()
    image.filepath="//../models/prey/elephant.png"
    for packed in image.packed_files:
        packed.filepath=image.filepath
    node.image=image
    if old_image.users==0:
        bpy.data.images.remove(old_image)


if __name__=="__main__":
    args=sys.argv[sys.argv.index("--")+1:]
    elephant=args[0]=="--elephant"
    sheet,project,destination=(Path(a).resolve() for a in args[int(elephant):])
    source=bpy.data.images.load(str(sheet))
    if elephant:
        rebake_elephant(source,project)
    else:
        swatches=swatch_pixels(source)
        hide=bpy.data.images.load(str(project/"assets/art/elephant-hide-generated.jpg"))
        swatches["elephant"]=hide_pixels(hide)
        bpy.data.images.remove(hide)
        visibility=[(c,c.hide_viewport) for c in bpy.data.collections]
        for c,_ in visibility:c.hide_viewport=False
        for name in PREY:bake(name,swatches[name],project)
        for c,value in visibility:c.hide_viewport=value
    bpy.data.images.remove(source)
    bpy.context.preferences.filepaths.save_version=0
    bpy.ops.wm.save_as_mainfile(filepath=str(destination),compress=True,relative_remap=False)
