"""Build reviewed prey forms and install their fitted Blender actions.

Blender CLI:
  blender -b --factory-startup -P scripts/rebuild-prey.py -- clay <review-dir>
  blender -b assets/blender/savanna.blend -P scripts/rebuild-prey.py -- \
    bind <review-dir>/prey-clay.blend <output.blend>
"""
import hashlib
import json
import math
from pathlib import Path
import struct
import sys

import bmesh
import bpy
from mathutils import Vector as V
from mathutils.bvhtree import BVHTree
from mathutils.geometry import barycentric_transform

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT/"scripts"))
from prey_forms import EARS, ELEPHANT_TRUNK, EYES, FORMS, LEGS, RADII, TAILS
from quadrupeds import SPEC, skeleton, xyz
from quadruped_motion import animate, smooth

COAT = {
    "gazelle": (0xc39455, 0xe3cda3),
    "zebra": (0xe0d2bb, 0xece3d2),
    "warthog": (0x8b715c, 0xad9983),
    "buffalo": (0x605245, 0x81715f),
    "giraffe": (0xc79b62, 0xe2bc81),
    "elephant": (0x998d7c, 0xb1a294),
}


def lerp(a, b, t):
    return a + (b-a)*t


def skin(a, b, t):
    return {key: lerp(a.get(key, 0), b.get(key, 0), t) for key in a.keys() | b.keys()}


def rgba(color):
    return tuple(((color >> i) & 255)/255 for i in (16,8,0))+(1.,)


def mix(a, b, t):
    return sum(round(lerp((a >> i)&255,(b >> i)&255,t)) << i for i in (16,8,0))


class Loft:
    def __init__(self, points, widths, weights, color, *, sides=12, planar=False, coated=False):
        self.vertices = []
        self.faces = []
        self.weights = []
        self.color = color
        self.coated = coated
        for j,(point,(width,depth)) in enumerate(zip(points,widths)):
            tang = (points[min(j+1,len(points)-1)]-points[max(j-1,0)]).normalized()
            across = V((1,0,0))
            if planar == "foot":
                along = V((0,0,1))
            elif planar:
                along = V((0,1,0))
            else:
                across = V((0,0,1)) if abs(tang.x)>.94 else across
                across = (across-tang*across.dot(tang)).normalized()
                along = tang.cross(across).normalized()
            for i in range(sides):
                angle = math.tau*i/sides
                self.vertices.append(point+across*(width*math.cos(angle))+along*(depth*math.sin(angle)))
                self.weights.append(weights if isinstance(weights,dict) else weights[j])
        for start in range(0,len(self.vertices)-sides,sides):
            for i in range(sides):
                a,b = start+i,start+(i+1)%sides
                self.faces.extend(((a,b,b+sides),(a,b+sides,a+sides)))
        end = len(self.vertices)-sides
        for i in range(1,sides-1):
            self.faces.extend(((0,i+1,i),(end,end+i,end+i+1)))


class Figure:
    def __init__(self, name):
        self.name = name
        self.origin,self.floor,self.withers,self.direction,*_ = FORMS[name]
        self.scale = SPEC[name][0]/(self.floor-self.withers)
        self.body = []
        self.details = []
        self.fit = {"legs": {}}
        self.coat, self.ventral = COAT[name]

    def point(self, p):
        x,u,v = p
        return V((x,self.floor-v,(u-self.origin)*self.direction))*self.scale

    def loft(self, points, widths, weights, color=None, *, sides=12, planar=False, join=False, coat=False):
        part = Loft(points, [(x*self.scale,y*self.scale) for x,y in widths],
                    weights, self.coat if color is None else color,
                    sides=sides, planar=planar, coated=coat or join)
        (self.body if join else self.details).append(part)

    def tube(self, path, radii, weights, color, *, sides=8, coat=False):
        self.loft([self.point(p) for p in path], [(r,r) if isinstance(r,(int,float)) else r for r in radii],
                  weights,color,sides=sides,coat=coat)

    def ear(self, root, tip, width):
        r,t = self.point(root),self.point(tip)
        axis = t-r
        cross = V((axis.y,-axis.x,0)).normalized()*width*self.scale
        # A tapered pinna with a concave inner plane facing forward.
        outline = [r,r+axis*.20+cross*.87,r+axis*.60+cross,t,
                   r+axis*.74-cross*.82,r+axis*.31-cross*.66]
        mid = r+axis*.57
        vertices = outline + [mid+V((0,0,-width*.4*self.scale)),mid-V((0,0,width*.42*self.scale))]
        faces = [(i,(i+1)%6,6) for i in range(6)] + [((i+1)%6,i,7) for i in range(6)]
        self.shell(vertices,faces,{"skull":1},mix(self.coat,0xb08868,.38),True)

    def shell(self, vertices, faces, weights, color, coat=False):
        part = Loft.__new__(Loft)
        part.vertices,part.faces,part.weights = vertices,faces,[weights]*len(vertices)
        part.color,part.coated = color,coat
        self.details.append(part)

    def anatomy(self):
        name = self.name
        _,_,_,_,fore,hind,head,mouth,barrel,neck,skull = FORMS[name]
        self.fit["body"] = [self.point((0,*p)) for p in (fore,hind,head)]
        self.mouth = self.point((0,*mouth))
        points = [self.point((0,u,(top+bottom)/2)) for u,top,bottom,_ in barrel]
        z0,z1 = points[1].z,points[-2].z
        self.loft(points,[(w,(bottom-top)/2) for _,top,bottom,w in barrel],
                  [skin({"loin":1},{"ribs":1},smooth((p.z-z0)/(z1-z0))) for p in points],
                  planar=True,join=True,sides=16)
        neck_weights = [skin({"ribs":1},{"neck":1},smooth(t*1.5)) for t in
                        (i/(len(neck)-1) for i in range(len(neck)))]
        neck_weights[-1] = {"neck":.12,"skull":.88}
        self.loft([self.point((0,u,v)) for u,v,_,_ in neck],
                  [(w,d) for _,_,w,d in neck],neck_weights,join=True,sides=14)
        self.loft([self.point((0,u,(top+bottom)/2)) for u,top,bottom,_ in skull],
                  [(w,(bottom-top)/2) for _,top,bottom,w in skull],{"skull":1},planar=True,join=True)
        for fore in (True,False):
            base = 0 if fore else 4
            radii = RADII[name][base:base+4]
            for sign in (-1,1):
                label = ("F" if fore else "H")+("L" if sign<0 else "R")
                p = [self.point((sign*x,u,v)) for x,u,v in LEGS[name][not fore]]
                self.fit["legs"][label] = (p[:-1], p[-1])
                a,k,h,f,toe = p
                top = a+V((-sign*radii[0][0]*.24,radii[0][1]*.37,0))*self.scale
                widths = [(radii[0][0]*.63,radii[0][1]*.74),radii[0],
                          tuple(lerp(x,y,.25) for x,y in zip(radii[0],radii[1])),radii[1],
                          tuple(lerp(x,y,.51) for x,y in zip(radii[1],radii[2])),radii[2],
                          tuple(lerp(x,y,.65) for x,y in zip(radii[2],radii[3])),radii[3]]
                w,u,l,c,b = [{key:1} for key in (("ribs" if fore else "loin"),
                              *(label+"_"+key for key in ("upper","lower","cannon","foot")))]
                self.loft([top,a,a.lerp(k,.43),k,k.lerp(h,.58),h,h.lerp(f,.55),f],
                          widths,[w,skin(w,u,.57),u,skin(u,l,.50),l,skin(l,c,.52),c,skin(c,b,.66)],
                          join=True)
                cloven = name not in ("zebra","elephant")
                radius = radii[-1][0]*{"elephant":1.14,"gazelle":1.58,"zebra":1.48,
                                      "buffalo":1.28}.get(name,1.33)
                deep = (toe.z-f.z)/self.scale*.54+radii[-1][1]*.58
                # Two blunt toes share the pastern. The planar plantar ring
                # defines a level footprint independently of the segment axis.
                for half in (-1,1) if cloven else (0,):
                    x = f.x+half*radius*.51*self.scale
                    z = lerp(f.z,toe.z,.34)
                    depth = deep*(.94 if half<0 else 1.)
                    r = radius*(.47 if cloven else 1.)
                    self.loft([V((x,0,z+.03*self.scale)),V((x,f.y*.24,z)),V((x,f.y*1.32,f.z))],
                              [(r*.89,depth*.92),(r,depth),(r*.80,depth*.66)],
                              b,0x726153 if name=="elephant" else 0x514233,
                              sides=8,planar="foot",coat=name=="elephant")
                if name=="elephant":
                    for dx in (-.59,0,.59):
                        tx=x+dx*radius*self.scale
                        self.loft([V((tx,self.scale*1.6,z+depth*.85*self.scale)),
                                   V((tx,self.scale*2.1,z+depth*1.01*self.scale))],
                                  [(radius*.24,1.65),(radius*.20,1.38)],b,0xb6a68c,sides=8,planar=True)
        tail = TAILS[name]
        tail_fit = self.fit["tail"] = [self.point(p) for p in tail]
        tail_r = {"gazelle":2.8,"zebra":4.3,"warthog":2.7,"buffalo":3.3,"giraffe":2.7,"elephant":4.0}[name]
        weights = [{"tail0":1}]+[{f"tail{i-1}":.35,f"tail{i}":.65} for i in range(1,4)]+[{"tail3":1}]
        self.tube(tail,[tail_r*r for r in (1.1,.83,.67,.58,.55)],weights,self.coat,coat=True)
        tip,prev = tail_fit[-1],tail_fit[-2]
        end = tip+(tip-prev).normalized()*tail_r*1.8*self.scale
        self.loft([tip.lerp(prev,.27),tip,end],[(tail_r*.56,tail_r*.56),(tail_r,tail_r),(tail_r*.18,tail_r*.26)],
                  {"tail3":1},0x564235,sides=8)
        self.features()

    def features(self):
        name = self.name
        sx,u,v,eye = EYES[name]
        skull = {"skull":1}
        for sign in (-1,1):
            # A shallow eyelid, iris and single dark pupil sit on the skull.
            def eye_shell(x, h, color):
                self.loft([self.point((sign*x,u-eye*.77,v)),
                           self.point((sign*(x+eye*.11),u,v)),
                           self.point((sign*x,u+eye*.77,v))],
                          [(eye*.22,eye*.25*h),(eye*.29,eye*.57*h),(eye*.14,eye*.23*h)],
                          skull,color,sides=8,planar=True)
            eye_shell(sx,1.24,0x5a4737)
            eye_shell(sx+eye*.23,.82,0xa6743c if name!="zebra" else 0x816047)
            eye_shell(sx+eye*.43,.70,0x211b17)
            if name in EARS:
                root,tip,width = EARS[name]
                self.ear((sign*root[0],*root[1:]),(sign*tip[0],*tip[1:]),width)
            def ribbon(path, radii, color, sides=8, coat=False):
                self.tube([(sign*x,y,z) for x,y,z in path],radii,skull,color,sides=sides,coat=coat)
            if name=="gazelle":
                ribbon([(5,146,117),(7.5,144,108),(11.5,141,98),(16,133,90),
                        (22,121,87),(22.5,114,84),(18,116,78),(14,122,73)],
                       [3.9,3.8,3.4,3.0,2.55,1.96,1.32,.22],0x5e513f,10)
                for i in range(4):
                    x,y,z = [(6.5,145,112),(8.3,143.5,105),(10.5,141.5,100),(12.9,138,95)][i]
                    r = 4.01-i*.22
                    ribbon([(x,y+.65,z+1.1),(x,y,z),(x,y-.65,z-1.0)],
                           [r*.92,r,r*.92],0x685846)
            if name=="buffalo":
                ribbon([(12,750,73),(25,753,78),(37,755,82),
                        (48,752,80),(57,747,71),(60,743,63),(57,739,56),(50,737,52)],
                       [(11,12),(10,11),(9,9),(8,7),(6,5),(4.3,3.8),(2.6,2.3),(.25,.25)],
                       0x8d7b61,12)
            if name=="warthog":
                ribbon([(16,531,117),(22,522,125),(25,513,122),(29,509,109),
                        (29,509,94),(27,514,80)],
                       [5.8,5.7,4.9,4.1,2.7,.32],0xe3cda2,10)
                ribbon([(20,548,94),(26,542,99),(23,535,103)],[5.,6.3,1.5],0x9c806a,coat=True)
            if name=="giraffe":
                ribbon([(4.4,1035,53),(5.1,1035,46),(5.5,1034,42),(5.0,1034,39)],
                       [2.3,1.6,2.1,1.5],0xa78054)
            if name=="elephant":
                # Broad dorsal edge and angular lobe; each ear has a thick
                # leading rim, a shallow cup and an inset caudal edge.
                outline = [(20,1264,108),(33,1283,90),(53,1301,92),(71,1306,109),
                           (72,1304,124),(65,1299,140),(52,1287,150),(37,1279,167),
                           (24,1269,153)]
                pts = [self.point((sign*x,y,z)) for x,y,z in outline]
                rim = [self.point((sign*lerp(x,43,.47),lerp(y,1265,.47)-5,lerp(z,126,.47)))
                       for x,y,z in outline]
                n = len(outline)
                pts += rim+[self.point((sign*43,1277,126)), self.point((sign*43,1302,123))]
                fs = [(j,(j+1)%n,(j+1)%n+n,j+n) for j in range(n)]
                fs += [(j+n,(j+1)%n+n,2*n) for j in range(n)]
                fs += [((j+1)%n,j,2*n+1) for j in range(n)]
                self.shell(pts,fs,skull,0xa28c7f,True)
                ribbon([(12,1245,163),(20,1240,168),(28,1233,174),
                        (34,1221,176),(37,1210,172)],
                       [6.8,6.4,5.1,3.1,.4],0xe1cca1,12)
        if name=="buffalo":
            # The central boss bridges both horn roots with a curved brow.
            self.loft([self.point(p) for p in ((0,763,78),(0,753,71),(0,746,73),(0,742,75))],
                      [(17,13),(24,15),(21,12),(14,8)],skull,0x87765e,
                      sides=16,planar=True)
        if name=="elephant":
            self.tube([row[:3] for row in ELEPHANT_TRUNK],
                      [row[3:] for row in ELEPHANT_TRUNK],
                      [skull,skull,skull,skin(skull,{"jaw":1},.32),skin(skull,{"jaw":1},.65),
                       {"jaw":1},{"jaw":1},{"jaw":1}],self.coat,sides=14,coat=True)
            self.trunk = self.details[-1]
        if name in ("zebra","warthog","giraffe"):
            mane = {
                "zebra": [(379,113,4),(385,100,11),(392,89,14),(401,77,16),
                          (410,68,13),(420,62,12),(432,59,9),(439,62,3)],
                "warthog": [(655,100,3),(639,95,7),(622,87,10),(607,79,13),
                            (594,76,14),(580,74,11),(570,68,9),(561,67,3)],
                "giraffe": [(1071,148,2),(1065,135,4),(1057,114,4),(1052,94,4),
                            (1048,75,4),(1043,58,2)],
            }[name]
            for index,((u,v,h),(u1,v1,h1)) in enumerate(zip(mane,mane[1:])):
                # A saw-cut ridge with a continuous root and restrained tips.
                half = 3.2 if name!="giraffe" else 2.0
                t = index/(len(mane)-2)
                w = skin({"ribs":1},{"neck":1},smooth(t*1.6))
                verts = [self.point(p) for p in ((-half,u,v+6),(half,u,v+6),
                         (-half,u1,v1+6),(half,u1,v1+6),(0,u,v-h),(0,u1,v1-h1*.57))]
                self.shell(verts,[(0,2,3,1),(0,4,5,2),(1,3,5,4),(2,5,3),(0,1,4)],w,0x534637)
        if name in ("warthog","buffalo","zebra"):
            *_,mouth,_,_,sections = FORMS[name]
            side_x,top,bottom,w = sections[-2]
            u,v = mouth
            depth = 3.8 if name=="warthog" else 3.3
            muzzle = 0xa38a73 if name=="warthog" else 0x6b584b
            self.tube([(0,u-self.direction*depth,v),(0,side_x+self.direction*1.6,v),
                       (0,u+self.direction*depth,v)],[(w*.87,depth*1.65),(w*.91,depth*1.52),(w*.63,depth*.94)],
                      skull,muzzle,sides=12)
            for side in (-1,1):
                self.tube([(w*.46*side,u+self.direction*depth*.56,v-1),
                           (w*.45*side,u+self.direction*depth*1.1,v-1.2)],
                          [(depth*.58,depth*.47),(depth*.46,depth*.30)],skull,0x4b3c32)


def mesh_from_parts(name, parts):
    vertices,faces = [],[]
    for part in parts:
        offset = len(vertices)
        vertices.extend(xyz(v) for v in part.vertices)
        faces.extend(tuple(v+offset for v in f) for f in part.faces)
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(vertices,[],faces)
    edit_mesh(mesh,lambda bm: None)
    return mesh


def edit_mesh(mesh, edit):
    bm = bmesh.new()
    bm.from_mesh(mesh)
    edit(bm)
    bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces))
    bm.to_mesh(mesh)
    bm.free()
    mesh.update()


def object_from(mesh, name):
    obj = bpy.data.objects.new(name,mesh)
    bpy.context.collection.objects.link(obj)
    return obj


def activate(obj):
    bpy.ops.object.select_all(action="DESELECT")
    bpy.context.view_layer.objects.active = obj
    obj.select_set(True)


def modifier(obj, kind, **settings):
    mod = obj.modifiers.new(kind,kind)
    for key,value in settings.items():
        setattr(mod,key,value)
    bpy.ops.object.modifier_apply(modifier=mod.name)


def sample_skin(parts, mesh, scale):
    basis = [V(t) for t in ((1,0,0),(0,1,0),(0,0,1))]
    trees = [(part,BVHTree.FromPolygons([xyz(p) for p in part.vertices],part.faces,all_triangles=True))
             for part in parts]
    weights,labels = [],[]
    for v in mesh.vertices:
        hits = []
        for region,(part,tree) in enumerate(trees):
            p,_,i,d = tree.find_nearest(v.co)
            hits.append((d,region,p,i))
        hits.sort(key=lambda e:e[:2])
        closest = hits[0][0]
        fused = {}
        for d,region,p,i in hits:
            if d-closest>4.*scale:
                break
            part = parts[region]
            indices = part.faces[i]
            coeff = barycentric_transform(p,*(xyz(part.vertices[j]) for j in indices),*basis)
            a = math.exp(-((d-closest)/(2.0*scale))**2)
            for t,j in zip(coeff,indices):
                for bone,w in part.weights[j].items():
                    fused[bone] = fused.get(bone,0) + max(0,t)*a*w
        ranked = sorted(fused.items(),key=lambda kv: (-kv[1],kv[0]))[:4]
        denominator = sum(w for _,w in ranked)
        weights.append({k:w/denominator for k,w in ranked if w>0})
        labels.append(hits[0][1])
    return weights,labels


def generate(name):
    fig = Figure(name)
    fig.anatomy()
    solid = object_from(mesh_from_parts(name+" union",fig.body),name+" union")
    activate(solid)
    solid.data.remesh_voxel_size = fig.scale*.79
    bpy.ops.object.voxel_remesh()
    modifier(solid,"SMOOTH",factor=.61,iterations=7)
    solid.data.calc_loop_triangles()
    budget = 1680 if name not in ("giraffe","elephant") else 2100
    modifier(solid,"DECIMATE",ratio=min(1.,budget/len(solid.data.loop_triangles)),use_collapse_triangulate=True)
    mesh = solid.data
    weights,labels = sample_skin(fig.body,mesh,fig.scale)
    vertices = [v.co[:] for v in mesh.vertices]
    faces = [p.vertices[:] for p in mesh.polygons]
    colors = []
    for v,region in zip(mesh.vertices,labels):
        n = v.normal
        hue = mix(fig.coat,fig.ventral,max(0,-n.z)*.33)
        if region==2:
            hue = mix(hue,fig.ventral,.17)
        colors.append(rgba(hue))
    nskin = len(faces)
    face_coats = [True]*nskin
    trunk_vertices = range(0)
    for part in fig.details:
        offset = len(vertices)
        if part is getattr(fig,"trunk",None):
            trunk_vertices = range(offset,offset+len(part.vertices))
        vertices.extend(tuple(xyz(p)) for p in part.vertices)
        faces.extend(tuple(i+offset for i in f) for f in part.faces)
        colors.extend([rgba(part.color)]*len(part.vertices))
        weights.extend(part.weights)
        face_coats.extend([part.coated]*len(part.faces))
    bpy.data.objects.remove(solid,do_unlink=True)
    bpy.data.meshes.remove(mesh)
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(vertices,[],faces)
    edit_mesh(mesh,lambda bm: None)
    obj = object_from(mesh,name)
    for p in mesh.polygons:
        p.use_smooth = True
    # Keep the large planes legible while smoothing remesh triangles on
    # rounded cheeks, knees and barrel. Clamp shade breaks to structural edges.
    edit_mesh(mesh,lambda bm: [setattr(e,"smooth",False) for e in bm.edges
                               if e.is_manifold and e.calc_face_angle()>.51
                               and not all(v.index in trunk_vertices for v in e.verts)])
    for label in ("Coat","Detail"):
        mat = bpy.data.materials.get(label) or bpy.data.materials.new(label)
        mesh.materials.append(mat)
    for p,value in zip(mesh.polygons,face_coats):
        p.material_index = 0 if value else 1
    color = mesh.color_attributes.new(name="Color",type="BYTE_COLOR",domain="POINT")
    for data,hue in zip(color.data,colors):
        data.color_srgb = hue
    # Persist fitting guides until the orthographic gate. They are vertex
    # attributes here, not a skeleton or a pose deformation.
    obj["binding"] = json.dumps(weights,sort_keys=True)
    obj["lod_ratios"] = [1.,.66,.37]
    obj["form_sha"] = geometry_hash(mesh)
    mesh.calc_loop_triangles()
    print(name,len(mesh.loop_triangles),obj["form_sha"],flush=True)
    return obj


def geometry_hash(mesh):
    h = hashlib.sha256()
    h.update(struct.pack("<I",len(mesh.vertices)))
    for v in mesh.vertices:
        h.update(struct.pack("<3f",*v.co))
    for p in mesh.polygons:
        h.update(struct.pack("<B",len(p.vertices)))
        h.update(struct.pack("<"+"I"*len(p.vertices),*p.vertices))
    return h.hexdigest()


def save(path):
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=str(path),compress=True,relative_remap=False)


def clay(directory):
    directory.mkdir(parents=True,exist_ok=True)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    objs = [generate(name) for name in FORMS]
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.render.resolution_x = 650
    scene.render.resolution_y = 540
    scene.render.resolution_percentage = 100
    scene.render.image_settings.color_mode = "RGBA"
    scene.render.film_transparent = True
    s = scene.display.shading
    s.light,s.color_type,s.single_color = "STUDIO","SINGLE",(.83,.83,.83)
    s.studiolight_rotate_z = .65
    s.show_cavity = s.show_shadows = False
    scene.view_settings.view_transform = "Standard"
    cam = object_from(bpy.data.cameras.new("Orthographic"),"Orthographic")
    cam.data.type = "ORTHO"
    scene.camera = cam
    metrics = {}
    for obj in objs:
        name = obj.name
        fig = Figure(name)
        lo = V(tuple(min(v.co[k] for v in obj.data.vertices) for k in range(3)))
        hi = V(tuple(max(v.co[k] for v in obj.data.vertices) for k in range(3)))
        center = (lo+hi)/2
        metrics[name] = [*lo,*hi]
        for other in objs:
            other.hide_render = other != obj
        for label,axis,h in (("side",(-fig.direction,0,0),hi.y-lo.y),
                             ("front",(0,-1,0),hi.x-lo.x),("top",(0,-.001,1),hi.y-lo.y)):
            direction = V(axis)
            cam.location = center+direction*12
            cam.rotation_euler = (-direction).to_track_quat("-Z","Y").to_euler()
            cam.data.ortho_scale = 1.16*max(h,(hi.z-lo.z)*650/540)
            if label=="top":
                cam.data.ortho_scale = 1.2*max(h,hi.x-lo.x)
            scene.render.filepath = str(directory/f"{name}-{label}.png")
            bpy.ops.render.render(write_still=True)
    for obj in objs:
        obj.hide_render = False
    (directory/"bounds.json").write_text(json.dumps(metrics,indent=2)+"\n")
    save(directory/"prey-clay.blend")


def bind(source, destination):
    gaits = json.loads((ROOT/"assets/models/gaits.json").read_text())
    hidden = [(c,c.hide_viewport) for c in bpy.data.collections]
    for c,_ in hidden:
        c.hide_viewport = False
    guides = [bpy.data.materials.new(key) for key in ("Coat","Detail")]
    for name in FORMS:
        fig = Figure(name)
        fig.anatomy()
        original = bpy.data.objects[name]
        old_rig = bpy.data.objects[original["rig"]]
        bone_names = [b.name for b in old_rig.data.bones]
        previous = {a["clip"]: (a["frames"],a["loop"]) for a in bpy.data.actions
                    if a.name.startswith(old_rig.name+" / ")}
        obj_col,rig_col = list(original.users_collection),list(old_rig.users_collection)
        for action in list(bpy.data.actions):
            if action.name.startswith(old_rig.name+" / "):
                bpy.data.actions.remove(action,do_unlink=True)
        base_mesh, base_rig = original.data,old_rig.data
        bpy.data.objects.remove(original,do_unlink=True)
        bpy.data.objects.remove(old_rig,do_unlink=True)
        bpy.data.meshes.remove(base_mesh)
        bpy.data.armatures.remove(base_rig)
        with bpy.data.libraries.load(str(source),link=False) as (available,request):
            assert name in available.objects
            request.objects = [name]
        draft, = request.objects
        # Own the approved mesh data in this scene. Appending directly can
        # persist Blender's weak reference to the temporary review file.
        obj = draft.copy()
        obj.data = draft.data.copy()
        imported = draft.data
        materials = list(imported.materials)
        bpy.data.objects.remove(draft,do_unlink=True)
        bpy.data.meshes.remove(imported)
        obj.name = obj.data.name = name
        for index,guide in enumerate(guides):
            obj.data.materials[index] = guide
        for mat in materials:
            if mat.users==0:
                bpy.data.materials.remove(mat)
        for c in obj_col:
            c.objects.link(obj)
        assert obj["form_sha"] == geometry_hash(obj.data), name
        activate(obj)
        rig,legs,_ = skeleton(name,fig.fit)
        assert [b.name for b in rig.data.bones] == bone_names, name
        for c in list(rig.users_collection):
            c.objects.unlink(rig)
        for c in rig_col:
            c.objects.link(rig)
        groups = {key:obj.vertex_groups.new(name=key) for key in bone_names}
        for i,weights in enumerate(json.loads(obj["binding"])):
            assert 1 <= len(weights) <= 4 and abs(sum(weights.values())-1)<1e-6
            for bone,w in weights.items():
                groups[bone].add([i],w,"REPLACE")
        del obj["binding"]
        modifier = obj.modifiers.new("Fitted rig","ARMATURE")
        modifier.object = rig
        obj["asset"],obj["rig"] = name,rig.name
        fore,hind,head = fig.fit["body"]
        spec = list(SPEC[name])
        spec[:4] = [fore.y,hind.y,fore.z,hind.z]
        spec[6] = head
        mouth = fig.mouth-head
        drink = ((mouth.y,mouth.z),spec[0]*.18,fig.mouth.z+spec[0]*.43)
        rig["drink_fit"] = (*drink[0],drink[1],drink[2])
        rig["tail_clearance"] = name in ("zebra","buffalo")
        trunk = getattr(fig,"trunk",None)
        trunk_samples = [(xyz(p),w.get("jaw",0.))
                         for p,w in zip(trunk.vertices,trunk.weights)] if trunk else ()
        animate(name,rig,legs,spec,gaits[name],plant_feet=True,tail_clearance=rig["tail_clearance"],
                drink_fit=drink,trunk_samples=trunk_samples)
        assert previous == {a["clip"]:(a["frames"],a["loop"]) for a in bpy.data.actions
                            if a.name.startswith(rig.name+" / ")}, name
        print("BOUND",name,len(bone_names),flush=True)
    for c,flag in hidden:
        c.hide_viewport = flag
    save(destination)


if __name__ == "__main__":
    mode,*args = sys.argv[sys.argv.index("--")+1:]
    {"clay":clay,"bind":bind}[mode](*map(Path,args))
