"""Native Blender meshes, armatures and animation; deterministic SPM export.

Run through blender-models.sh. `export` reads the edited .blend without
recreating any mesh or action. Coordinates in modeling helpers are game meters.
"""
import bpy
import json
import math
import struct
import sys
from pathlib import Path
from mathutils import Matrix, Vector

MODE, ROOT, *INPUT = sys.argv[sys.argv.index("--") + 1:]
ROOT = Path(ROOT)
C = Matrix(((1, 0, 0, 0), (0, 0, -1, 0), (0, 1, 0, 0), (0, 0, 0, 1)))
CI = C.inverted()
ASSETS = []


def xyz(p):
    return (p[0], -p[2], p[1])


def rgb(c):
    return ((c >> 16) / 255, ((c >> 8) & 255) / 255, (c & 255) / 255, 1)


def mix(a, b, t):
    t = max(0, min(1, t))
    return sum(int(((a >> s) & 255) * (1-t) + ((b >> s) & 255) * t) << s for s in (16, 8, 0))


class Builder:
    def __init__(self):
        self.vertices, self.faces, self.colors, self.weights = [], [], [], []
        self.front_faces = []

    def vertex(self, p, color, bone="root", second=None, weight=1., alpha=1.):
        self.vertices.append(xyz(p))
        self.colors.append((*rgb(color)[:3], alpha))
        self.weights.append([(bone, weight)] + ([(second, 1-weight)] if second else []))
        return len(self.vertices)-1

    def face(self, *indices):
        self.faces.append(indices)

    def tube(self, centers, radii, color, sides=8, bone="root", weights=None):
        # Elliptical loft; radii are X and Y around the longitudinal axis.
        rings = []
        for j, (p, radius) in enumerate(zip(centers, radii)):
            weight = weights[j] if weights else (bone, None, 1.)
            rings.append([self.vertex(
                (p[0] + radius[0]*math.cos(a), p[1]+radius[1]*math.sin(a), p[2]),
                color(j, a) if callable(color) else color, *weight,
            ) for a in [i*math.tau/sides for i in range(sides)]])
        for a, b in zip(rings, rings[1:]):
            for i in range(sides):
                n = (i+1) % sides
                self.face(a[i], a[n], b[n], b[i])
        self.face(*reversed(rings[0]))
        self.face(*rings[-1])

    def oval(self, p, scale, color, bone="root", rings=4, sides=8):
        # Small end caps avoid duplicate pole vertices and zero-area faces.
        centers, radii = [], []
        for j in range(rings+1):
            a = -math.pi/2 + math.pi*j/rings
            centers.append((p[0], p[1], p[2]+scale[2]*math.sin(a)))
            radii.append((scale[0]*max(.025, math.cos(a)), scale[1]*max(.025, math.cos(a))))
        self.tube(centers, radii, color, sides, bone)

    def beam(self, a, b, ra, rb, color, bone="root", sides=6, second=None):
        axis = (Vector(b)-Vector(a)).normalized()
        right = axis.cross(Vector((0, 1, 0)) if abs(axis.y)<.9 else Vector((1, 0, 0))).normalized()
        up = axis.cross(right)
        rings = []
        for j, (p, radius) in enumerate(((a, ra), (b, rb))):
            rings.append([self.vertex(Vector(p) + radius*(right*math.cos(t)+up*math.sin(t)),
                                      color, second if second and j else bone)
                          for t in [i*math.tau/sides for i in range(sides)]])
        for i in range(sides):
            n = (i+1) % sides
            self.face(rings[0][i], rings[0][n], rings[1][n], rings[1][i])
        self.face(*reversed(rings[0]))
        self.face(*rings[1])

    def wedge(self, root, tip, width, color, bone="root"):
        a = self.vertex((root[0]-width, root[1], root[2]), color, bone)
        b = self.vertex((root[0]+width, root[1], root[2]), color, bone)
        c = self.vertex((root[0], root[1]+width*.65, root[2]+width*.45), color, bone)
        d = self.vertex(tip, color, bone)
        self.face(a, c, b)
        self.face(a, b, d)
        self.face(b, c, d)
        self.face(c, a, d)

    def object(self, name, rig=None, smooth=True):
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(self.vertices, [], self.faces)
        mesh.update()
        obj = bpy.data.objects.new(name, mesh)
        bpy.context.collection.objects.link(obj)
        bpy.context.view_layer.objects.active = obj
        obj.select_set(True)
        # Closed solids have an outside. Open terrain and ridge strips retain
        # the explicit winding of the collision-aligned source faces.
        if not name.startswith(("terrain_","water_","lakebed_","perimeter_","barrier_")):
            bpy.ops.object.mode_set(mode="EDIT")
            bpy.ops.mesh.select_all(action="SELECT")
            bpy.ops.mesh.normals_make_consistent(inside=False)
            bpy.ops.object.mode_set(mode="OBJECT")
        for i in self.front_faces:
            if mesh.polygons[i].normal.y > 0:
                mesh.polygons[i].flip()
        mesh.update()
        color = mesh.color_attributes.new(name="Color", type="BYTE_COLOR", domain="POINT")
        for v, c in zip(color.data, self.colors):
            v.color_srgb = c
        for poly in mesh.polygons:
            poly.use_smooth = smooth
        if rig:
            for bone in rig.data.bones:
                obj.vertex_groups.new(name=bone.name)
            for i, weights in enumerate(self.weights):
                for bone, weight in weights:
                    obj.vertex_groups[bone].add([i], weight, "REPLACE")
            mod = obj.modifiers.new("Armature", "ARMATURE")
            mod.object = rig
            obj["rig"] = rig.name
        obj["asset"] = name
        obj["lod_ratios"] = [1., .75, .50] if rig else [1., 1., 1.]
        material = bpy.data.materials.get("Savanna vertex paint")
        if not material:
            material = bpy.data.materials.new("Savanna vertex paint")
            material.use_nodes = True
            node = material.node_tree.nodes.new("ShaderNodeVertexColor")
            node.layer_name = "Color"
            bsdf = material.node_tree.nodes.get("Principled BSDF")
            material.node_tree.links.new(node.outputs["Color"], bsdf.inputs["Base Color"])
            bsdf.inputs["Roughness"].default_value = .85
        obj.data.materials.append(material)
        obj.select_set(False)
        ASSETS.append(obj)
        return obj


def cliff_uv(obj):
    """Project each cliff panel into the padded sandstone island."""
    mesh = obj.data
    uv = mesh.uv_layers.active or mesh.uv_layers.new(name="UVMap")
    for face in mesh.polygons:
        points = [mesh.vertices[mesh.loops[li].vertex_index].co for li in face.loop_indices]
        origin = points[0]
        along = (points[1] - origin).normalized()
        across = face.normal.cross(along).normalized()
        coordinates = [((p-origin).dot(along), (p-origin).dot(across)) for p in points]
        lo = [min(p[i] for p in coordinates) for i in range(2)]
        span = [max(p[i] for p in coordinates)-lo[i] for i in range(2)]
        scale = max(12., *span)
        for li, (u, v) in zip(face.loop_indices, coordinates):
            # The authoring atlas is 2048x1024. Cell eight holds sandstone.
            uv.data[li].uv = ((12+232*(u-lo[0])/scale)/2048,
                             (268+232*(v-lo[1])/scale)/1024)


def uv_material(obj):
    """Store editable UV islands in a shared padded material atlas."""
    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    if obj["asset"].startswith(("terrain_", "perimeter_", "barrier_")):
        # World-space UVs do not depend on editor visibility or selection.
        uv = obj.data.uv_layers.new(name="UVMap")
        for loop in obj.data.loops:
            p = CI @ obj.data.vertices[loop.vertex_index].co
            uv.data[loop.index].uv = ((p.x+p.z)/12, p.y/12)
    else:
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.uv.smart_project(angle_limit=1.15, island_margin=.025)
        bpy.ops.object.mode_set(mode="OBJECT")
    default = {"lion":0,"lioness":0,"cub":0,"zebra":4,"giraffe":5,"elephant":6,"hyena":7,
               "buffalo":12,"gazelle":13,"warthog":14,"acacia":10,"bush":10,
               "grass":11,"flower":11,"bone":15,"den":8,"horizon":8,
               "territory_stone":8,"rock":8,"painted_rock":8,"ridge_rock":8}
    name = obj["asset"]
    tile = 15 if name.startswith("bones_") else default.get(name,8)
    mesh = obj.data
    colors = mesh.color_attributes["Color"]
    uv = mesh.uv_layers.active
    face_range=obj.get("face_range",[0,0])
    center=Vector(obj.get("face_center",(0,0,0)))
    face_scale=obj.get("face_scale",1.)
    # Keep neutral vertex tint on painted frontal fur and retain the sculpt's
    # vertex pigment on the neck, ear backs and sides of the skull.
    pigment=mesh.color_attributes.new(name="Albedo",type="BYTE_COLOR",domain="CORNER")
    for face in mesh.polygons:
        color = [sum(colors.data[v].color_srgb[i] for v in face.vertices)/len(face.vertices) for i in range(3)]
        choice = tile
        if name in ("lion","lioness","cub"):
            if max(color)<.28:
                choice = -1
            elif color[0]<.68 and color[0]>color[2]*1.35:
                choice = 1
            if face.index>=obj.get("mane_first_face",2**30):
                choice=1
            local=(CI @ face.center-center)/face_scale
            if face_range[0]<=face.index<face_range[1] and local.z>.15:
                choice=3
            if face_range[0]<=face.index<obj.get("skull_end",0):
                choice=2
        if name=="den":
            choice = 10 if color[1]>color[0]*1.03 else 9 if max(color)<.48 else 8
            if face.index>=obj.get("floor_first_face",2**30):
                choice=-1
        if name=="acacia" and color[0]>color[1]:
            choice = 9
        if obj.get("surface_color"):
            choice = -1
        for li in face.loop_indices:
            vi=mesh.loops[li].vertex_index
            pigment.data[li].color_srgb=(1.,1.,1.,1.) if choice in (2,3) else colors.data[vi].color_srgb
            if name.startswith("terrain_") or name.startswith("water_"):
                p = CI @ mesh.vertices[mesh.loops[li].vertex_index].co
                uv.data[li].uv = (p.x/12, 1-p.z/12)
            elif choice<0:
                uv.data[li].uv = (.004, .996)
            else:
                u,v = uv.data[li].uv
                if name in ("zebra","giraffe","hyena"):
                    p = CI @ mesh.vertices[mesh.loops[li].vertex_index].co
                    span,height_ = (4.4,5.7) if name=="giraffe" else (3.7,2.7)
                    u = max(0,min(1,(p.z+span*.52)/span))
                    v = max(0,min(1,p.y/height_))
                if name in ("lion","lioness","cub"):
                    p=CI @ mesh.vertices[mesh.loops[li].vertex_index].co
                    if choice==2:
                        j,i=divmod(vi-obj["skull_first_vertex"],48)
                        u=math.acos(max(-1,min(1,math.sin(i*math.tau/48))))/math.pi
                        v=j/32
                    elif choice==3:
                        u=.5+(p.x-center.x)/face_scale
                        v=((p.y-center.y)/face_scale+.41)/.90
                    elif face.index>=obj.get("mane_first_face",2**30):
                        u=abs(math.atan2(p.x,p.y-1.78))/math.pi
                        v=.18+.64*(p.z+.64)/2-.19*max(0,1.55-p.y)
                    elif p.z>.99:
                        u=.5+p.x*.9
                        v=(p.y-1.03)*.69
                    else:
                        u=(p.z+2.85)/4.6
                        v=(p.y+.05)/2.55
                    u,v=max(0,min(1,u)),max(0,min(1,v))
                uv.data[li].uv = ((choice%4+(12+u*232)/256)/4,
                                 1-(choice//4+(12+(1-v)*232)/256)/4)
    if not name.startswith(("terrain_", "water_", "lakebed_")):
        for loop in uv.data:
            loop.uv.x *= .5
        if name == "den":
            for face in mesh.polygons:
                if not all(0 <= uv.data[li].uv.x < .125 and .25 < uv.data[li].uv.y < .5
                           for li in face.loop_indices):
                    continue
                for li in face.loop_indices:
                    p = uv.data[li].uv
                    u, v = (p.x*2048-12)/232, (p.y*1024-268)/232
                    p.x, p.y = (1048+u*976)/2048, (24+v*976)/1024
        obj["wide_atlas"] = True
    if name.startswith(("perimeter_", "barrier_")):
        cliff_uv(obj)
    image = bpy.data.images.get("surfaces.png")
    if image is None:
        image = bpy.data.images.load(str(ROOT/"assets/models/surfaces.png"))
    if not image.packed_file:
        image.pack()
        image.filepath = "//../models/surfaces.png"
    material = mesh.materials[0]
    nodes = material.node_tree.nodes
    next(n for n in nodes if n.type=="VERTEX_COLOR").layer_name="Albedo"
    if not nodes.get("Generated surfaces"):
        tex = nodes.new("ShaderNodeTexImage")
        tex.name, tex.image = "Generated surfaces",image
        multiply = nodes.new("ShaderNodeMixRGB")
        multiply.blend_type = "MULTIPLY"
        multiply.inputs[0].default_value = 1
        vertex = next(n for n in nodes if n.type=="VERTEX_COLOR")
        links = material.node_tree.links
        links.new(vertex.outputs["Color"],multiply.inputs[1])
        links.new(tex.outputs["Color"],multiply.inputs[2])
        links.new(multiply.outputs[0],nodes.get("Principled BSDF").inputs["Base Color"])
    obj.select_set(False)






def bones(name, y, length, width, head, legs):
    b = Builder()
    bone = 0xe1d4ad
    b.beam((0,.30,-length),(0,.35,length),.07,.055,bone)
    for i in range(7):
        z = -length*.65 + length*1.3*i/6
        for side in (-1,1):
            a,bend,end = (0,.33,z),(side*width*.85,.19,z+.04),(side*width*.6,.07,z+.07)
            b.beam(a,bend,.034,.03,bone,sides=4)
            b.beam(bend,end,.03,.023,bone,sides=4)
    b.oval((.10,.26,length+.26),(.19,.18,.28),0xe9ddbd,rings=3,sides=7)
    for _, _, _, hip, knee, ankle, _, side in legs:
        start = (side*width*.6,.23,hip[2])
        middle = (side*width*1.35,.10,hip[2]+.22)
        end = (side*width*1.8,.07,hip[2]+.48)
        b.beam(start,middle,.055,.035,bone,sides=5)
        b.beam(middle,end,.035,.024,bone,sides=5)
    if name in ("gazelle","giraffe","buffalo","elephant","warthog"):
        for side in (-1,1):
            b.beam((side*.11,.33,length+.35),(side*.28,.42,length+.65),.055,.015,0xcbbd99,sides=5)
    b.object("bones_"+name)


def scenery(world):
    import savanna_flora
    savanna_flora.acacia(Builder,world)
    savanna_flora.thicket(Builder)
    savanna_flora.ground_cover(Builder)
    for name, painted in (("rock",False),("painted_rock",True),("ridge_rock",False)):
        b = Builder()
        scale = (3.1,4.,2.8) if name=="ridge_rock" else (1.17,1.39,.97)
        rings = []
        for j in range(3):
            ring = []
            for i in range(8):
                a = i*math.tau/8
                facet = math.sin(i*2.7+.75)
                r = (.75,1.,.56)[j]
                p = (math.sin(a)*scale[0]*r,(-.32,.24*scale[1],.88*scale[1])[j]+facet*.07*scale[1],math.cos(a)*scale[2]*r)
                color = 0xc9a27a if painted else 0xb09b72
                if painted and j>0 and i in (0,1,7):
                    color = mix(color,0x8f3d29,.8)
                ring.append(b.vertex(p,color))
            rings.append(ring)
        for a,c in zip(rings,rings[1:]):
            for i in range(8):
                n = (i+1)%8
                b.face(a[i],a[n],c[n],c[i])
        b.face(*reversed(rings[0]))
        b.face(*rings[-1])
        b.object(name,smooth=False)
    b = Builder()
    b.beam((0,.08,-1),(0,1.2,-.3),.13,.10,0xe1d4ad)
    b.beam((0,1.2,-.3),(0,1.35,.5),.10,.09,0xe1d4ad)
    b.beam((0,1.35,.5),(0,.1,1),.09,.05,0xe1d4ad)
    b.object("bone")
    b = Builder()
    for p,s,c in (((-3.1,1.2,1.7),(2.1,2.5,2.3),0xb59a6e),((3.1,1.15,1.7),(1.8,2.1,2.4),0xac9067),
                  ((0,3.5,2.4),(4.5,1.05,2.2),0xc2a779),((0,1.25,3.5),(2.8,1.7,.5),0x6b634b)):
        b.oval(p,s,c,rings=3,sides=7)
    b.object("den")
    b = Builder()
    b.oval((0,.4,0),(1.7,.65,1.35),0xa5865c,rings=3,sides=7)
    b.oval((0,1.65,0),(.8,1.6,.56),0xc6ab78,rings=3,sides=7)
    for j in range(3):
        b.beam((-.3+j*.28,1.4,.52),(-.3+j*.28,2.1,.52),.045,.045,0x7f5f40,sides=5)
    b.object("territory_stone")
    b = Builder()
    b.oval((0,0,0),(1,1,1),0x91a395,rings=4,sides=7)
    b.object("horizon")


def sync_ground_heights(world):
    """Move the ground along Y in game space, retaining painted colors and UVs."""
    points = world["points"]
    radius = world["grid_radius"]

    def y_at(x, z):
        return points[(z + radius) * (2 * radius + 1) + x + radius][1]

    for obj in bpy.data.objects:
        if not obj.get("asset", "").startswith("terrain_"):
            continue
        changed = False
        for v in obj.data.vertices:
            x = v.co.x / 2
            z = -v.co.y / 2
            ix = min(math.floor(x), radius - 1)
            iz = min(math.floor(z), radius - 1)
            u, w = x - ix, z - iz
            minor, major = sorted((u, w))
            middle = (ix, iz + 1) if w >= u else (ix + 1, iz)
            y = y_at(ix, iz) * (1 - major) + y_at(*middle) * (major - minor) + y_at(ix + 1, iz + 1) * minor
            if abs(y - v.co.z) > 1e-5:
                v.co.z = y
                changed = True
        if changed:
            obj.data.update()


def terrain(world, *, ground_only=False):
    points = world["points"]
    radius = world["grid_radius"]
    tiles = radius // 12
    def point(x,z):
        return points[(z+radius)*(2*radius+1)+x+radius]
    def crossing(a,b,level):
        if (a[0],a[2])>(b[0],b[2]):
            a,b = b,a
        t = (level-a[1])/(b[1]-a[1])
        return [a[i]+(b[i]-a[i])*t for i in range(3)]+[mix(int(a[3]),int(b[3]),t)]
    def clip(tri, wet, level):
        out = []
        for a,b in zip(tri,tri[1:]+tri[:1]):
            keep_a,keep_b = (a[1]<level)==wet,(b[1]<level)==wet
            if keep_a:
                out.append(a)
            if keep_a!=keep_b:
                out.append(crossing(a,b,level))
        return out
    waters = [Builder(),Builder()]
    for iz in range(-tiles,tiles):
        for ix in range(-tiles,tiles):
            b = Builder()
            for z in range(12):
                for x in range(12):
                    px,pz = ix*12+x, iz*12+z
                    corners = [point(px,pz),point(px,pz+1),point(px+1,pz+1),point(px+1,pz)]
                    levels = [p[6] for p in corners if p[6] is not None]
                    for face in ((0,1,2),(0,2,3)):
                        tri = [corners[i][:3]+[corners[i][5]] for i in face]
                        if levels:
                            level = levels[0]
                            dry = clip(tri,False,level)
                            wet = clip(tri,True,level)
                            ids = [b.vertex(p[:3],mix(int(p[3]),0x849881,.7*max(0,1-(p[1]-level)/(.28 if level>0 else .17))))
                                   for p in dry]
                            for j in range(1,len(ids)-1):
                                b.face(ids[0],ids[j],ids[j+1])
                            # 泉水低于岸线时，露出的岸底仍与碰撞地形一致。
                            if level > 0:
                                ids = [b.vertex(p[:3],mix(int(p[3]),0x849881,.7)) for p in wet]
                                for j in range(1,len(ids)-1):
                                    b.face(ids[0],ids[j],ids[j+1])
                            if ground_only:
                                continue
                            water = waters[1 if level>0 else 0]
                            ids = []
                            for p in wet:
                                depth = min(1,max(0,(level-p[1])/.4))
                                ids.append(water.vertex((p[0],level,p[2]),mix(0x849881,0x488980,depth),alpha=depth))
                            for j in range(1,len(ids)-1):
                                water.face(ids[0],ids[j],ids[j+1])
                        else:
                            ids = [b.vertex(p[:3],int(p[3])) for p in tri]
                            b.face(*ids)
            name = f"terrain_{ix+tiles}_{iz+tiles}"
            existing = bpy.data.objects.get(name) if ground_only else None
            obj = b.object(name,smooth=False)
            # Terrain geometry is locked to the collision sample grid.
            obj["collision_heightfield"] = True
            if ground_only:
                uv_material(obj)
                if existing:
                    mesh = existing.data
                    existing.data = obj.data
                    bpy.data.objects.remove(obj, do_unlink=True)
                    bpy.data.meshes.remove(mesh)
    if ground_only:
        return
    for i,b in enumerate(waters):
        b.object(f"water_{i}",smooth=False)["collision_heightfield"] = True
    def cliffs(name, faces):
        b = Builder()
        for face in faces:
            ids = [b.vertex(p,c) for p,c in zip(face["vertices"],face["colors"])]
            for quad in ((0,1,3,2),(2,3,5,4),(4,5,7,6)):
                b.face(*(ids[i] for i in quad))
        b.object(name,smooth=False)["collision_heightfield"] = True
    for i in range(0,len(world["cliffs"]),16):
        cliffs(f"perimeter_{i//16}",world["cliffs"][i:i+16])
    for barrier in world["barriers"]:
        if barrier["faces"]:
            cliffs("barrier_"+str(barrier["chapter"]),barrier["faces"])


def create():
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.object.select_all(action="SELECT")
    bpy.ops.object.delete(use_global=False)
    sys.path.insert(0,str(ROOT/"scripts"))
    import quadrupeds
    import quadruped_motion
    import sculpt_lion
    gaits=json.loads((ROOT/"assets/models/gaits.json").read_text())
    for name in quadrupeds.SPEC:
        if name=="lion":
            sculpt_lion.create(ROOT,Builder,bones,quadruped_motion.animate,gaits[name])
        else:
            quadrupeds.build(name,Builder,bones,quadruped_motion.animate,gaits)
    world = json.loads(Path(INPUT[0]).read_text())
    scenery(world)
    terrain(world)
    for obj in ASSETS:
        uv_material(obj)
    # Each model has its own collection, all at the origin for direct editing.
    for obj in list(bpy.context.scene.objects):
        collection = bpy.data.collections.new(obj.name)
        bpy.context.scene.collection.children.link(collection)
        for old in list(obj.users_collection):
            old.objects.unlink(obj)
        collection.objects.link(obj)
        collection.hide_render = True
        collection.hide_viewport = obj.name not in ("lion","lion rig")
    bpy.context.scene.render.fps = 30
    bpy.context.scene["pipeline"] = "Savanna Pride: editable vertex-painted meshes and skeletal actions"
    bpy.context.scene["coordinates"] = "Meters, Blender Z up; game X right / Y up / Z forward"
    bpy.context.scene["export"] = "scripts/blender-models.sh export"
    bpy.context.scene.frame_end = 24
    bpy.ops.wm.save_as_mainfile(filepath=str(ROOT/"assets/blender/savanna.blend"),check_existing=False)

def rebuild_animal(name):
    """Author one animal without changing the other meshes or their actions."""
    bpy.context.preferences.filepaths.save_version = 0
    sys.path.insert(0,str(ROOT/"scripts"))
    import quadrupeds
    import quadruped_motion
    for action in list(bpy.data.actions):
        if action.name.startswith(name+" rig / "):
            bpy.data.actions.remove(action,do_unlink=True)
    for key in (name,name+" rig","bones_"+name):
        obj=bpy.data.objects.get(key)
        if obj:
            bpy.data.objects.remove(obj,do_unlink=True)
    gaits=json.loads((ROOT/"assets/models/gaits.json").read_text())
    quadrupeds.build(name,Builder,bones,quadruped_motion.animate,gaits)
    for obj in ASSETS:
        uv_material(obj)
    for obj in [*ASSETS,bpy.data.objects[name+" rig"]]:
        collection=bpy.data.collections.get(obj.name)
        if collection is None:
            collection=bpy.data.collections.new(obj.name)
            bpy.context.scene.collection.children.link(collection)
        for old in list(obj.users_collection):
            old.objects.unlink(obj)
        collection.objects.link(obj)
        collection.hide_render=True
        collection.hide_viewport=True
    bpy.ops.wm.save_as_mainfile(filepath=str(ROOT/"assets/blender/savanna.blend"),check_existing=False)


def write_string(out, text):
    data = text.encode("utf8")
    out.extend(struct.pack("<H",len(data)))
    out.extend(data)


def action_slot(rig, action):
    rig.animation_data.action = action
    slot = next((s for s in action.slots if s.identifier==action.get("slot")), None)
    if slot:
        rig.animation_data.action_slot = slot


def export():
    sys.path.insert(0, str(ROOT/"scripts"))
    from material_atlas import TILES, SURFACES, remap
    for collection in bpy.data.collections:
        collection.hide_viewport = False
    out = bytearray(b"SPM3")
    objs = sorted((o for o in bpy.data.objects if "asset" in o), key=lambda o:o["asset"])
    out.extend(struct.pack("<H",len(objs)))
    report = {"format":"SPM3","source":"assets/blender/savanna.blend","models":[]}
    for obj in objs:
        write_string(out,obj["asset"])
        rig = bpy.data.objects.get(obj.get("rig",""))
        bones_ = list(rig.data.bones) if rig else []
        if obj["asset"] in ("lion", "lion_king"):
            assert [b.name for b in bones_[3:10]] == [
                "neck", "skull", "jaw", "mane_left", "mane_right", "mane_bib", "mane_nape"
            ], "Lion head and mane indices must match the runtime pose contract"
        out.extend(struct.pack("<B",len(bones_)))
        indices = {b.name:i for i,b in enumerate(bones_)}
        if rig:
            rig.animation_data.action = None
            for bone in rig.pose.bones:
                bone.rotation_euler = (0,0,0)
                bone.rotation_quaternion = (1,0,0,0)
                bone.location = (0,0,0)
        for mod in obj.modifiers:
            if mod.type=="ARMATURE":
                mod.show_viewport = False
        counts = []
        for ratio in obj["lod_ratios"]:
            decimate = None
            if ratio<1:
                decimate = obj.modifiers.new("Export LOD", "DECIMATE")
                decimate.ratio = ratio
            # Unhide collections to guarantee dependency graph evaluation.
            for collection in obj.users_collection:
                collection.hide_viewport = False
            evaluated = obj.evaluated_get(bpy.context.evaluated_depsgraph_get())
            mesh = evaluated.to_mesh(preserve_all_data_layers=True, depsgraph=bpy.context.evaluated_depsgraph_get())
            mesh.calc_loop_triangles()
            count = len(mesh.loop_triangles)*3
            counts.append(count//3)
            color = mesh.color_attributes.get("Golden paint") or mesh.color_attributes.get("Albedo") or mesh.color_attributes.get("Color")
            uv = mesh.uv_layers.active
            vertices, faces, lookup = [], [], {}
            for tri in mesh.loop_triangles:
                for vi, li in zip(tri.vertices,tri.loops):
                    v = mesh.vertices[vi]
                    p = CI @ v.co
                    n = CI.to_3x3() @ mesh.corner_normals[li].vector
                    c = color.data[vi if color.domain=="POINT" else li].color_srgb
                    weights = sorted(((indices[obj.vertex_groups[g.group].name],g.weight) for g in v.groups
                                      if g.weight>0 and obj.vertex_groups[g.group].name in indices),
                                     key=lambda g:-g[1])[:4]
                    if not weights:
                        weights = [(0,1.)]
                    total=sum(w for _,w in weights)
                    # Quantize to an exact unit sum while keeping rigid vertices rigid.
                    packed=[round(w/total*255) for _,w in weights]
                    packed[0]+=255-sum(packed)
                    groups=[i for i,_ in weights]+[0]*(4-len(weights))
                    packed+=[0]*(4-len(packed))
                    texcoord = uv.data[li].uv if uv else (.004,.996)
                    if not obj["asset"].startswith(("terrain_", "water_")):
                        tile = obj.data.materials[tri.material_index].get("atlas_tile")
                        texcoord = remap(texcoord, TILES[tile] if tile else SURFACES)
                    vertex = struct.pack("<8f12B",*p,*n,*texcoord,
                                         *(round(max(0,min(1,k))*255) for k in c),*groups,*packed)
                    if vertex not in lookup:
                        lookup[vertex] = len(vertices)
                        vertices.append(vertex)
                    faces.append(lookup[vertex])
            out.extend(struct.pack("<II",len(vertices),len(faces)))
            for vertex in vertices:
                out.extend(vertex)
            out.extend(struct.pack("<"+"I"*len(faces),*faces))
            evaluated.to_mesh_clear()
            if decimate:
                obj.modifiers.remove(decimate)
        actions = sorted((a for a in bpy.data.actions if rig and a.name.startswith(rig.name+" / ") and "clip" in a),
                         key=lambda a:a["clip"])
        out.extend(struct.pack("<B",len(actions)))
        for action in actions:
            write_string(out,action["clip"])
            frames = action["frames"]
            out.extend(struct.pack("<HB",frames,action["loop"]))
            action_slot(rig,action)
            for frame in range(1,frames+1):
                bpy.context.scene.frame_set(frame)
                for bone in bones_:
                    m = CI @ (rig.pose.bones[bone.name].matrix @ bone.matrix_local.inverted()) @ C
                    out.extend(struct.pack("<12f",*(m[r][c] for r in range(3) for c in range(4))))
        if rig:
            rig.animation_data.action = None
        for mod in obj.modifiers:
            if mod.type=="ARMATURE":
                mod.show_viewport = True
        report["models"].append({"name":obj["asset"],"triangles":counts,"bones":len(bones_),
                                 "clips":[a["clip"] for a in actions]})
        print(obj["asset"], counts, len(bones_), flush=True)
    (ROOT/"assets/models/savanna.spm").write_bytes(out)
    import hashlib
    report["bytes"], report["sha256"] = len(out), hashlib.sha256(out).hexdigest()
    (ROOT/"assets/models/manifest.json").write_text(json.dumps(report,indent=2)+"\n")
    print("Exported",len(objs),"models;",len(out),"bytes",flush=True)


if MODE=="cliff-uv":
    bpy.context.preferences.filepaths.save_version = 0
    for obj in bpy.data.objects:
        if obj.type == "MESH" and obj.get("asset", "").startswith(("perimeter_", "barrier_")):
            cliff_uv(obj)
    bpy.ops.wm.save_as_mainfile(filepath=str(ROOT/"assets/blender/savanna.blend"))
elif MODE=="golden":
    sys.path.insert(0,str(ROOT/"scripts"))
    import golden_meshes
    golden_meshes.paint(ROOT, json.loads(Path(INPUT[0]).read_text()))
elif MODE=="giraffe":
    rebuild_animal("giraffe")
elif MODE=="drinking":
    sys.path.insert(0,str(ROOT/"scripts"))
    import quadruped_motion
    quadruped_motion.add_drinking(ROOT)
elif MODE=="lion-motion":
    sys.path.insert(0,str(ROOT/"scripts"))
    import lion_motion
    lion_motion.author(ROOT)
elif MODE=="camp":
    sys.path.insert(0,str(ROOT/"scripts"))
    import savanna_camp
    savanna_camp.rebuild(Builder, uv_material, ROOT, json.loads(Path(INPUT[0]).read_text()))
elif MODE in ("water", "watershed", "spring-ground", "range"):
    sys.path.insert(0,str(ROOT/"scripts"))
    import savanna_water
    world = json.loads(Path(INPUT[0]).read_text())
    if MODE == "spring-ground":
        bpy.context.preferences.filepaths.save_version = 0
        sync_ground_heights(world)
    if MODE == "range":
        bpy.context.preferences.filepaths.save_version = 0
        for coll in bpy.data.collections:
            coll.hide_viewport = False
        for obj in list(bpy.data.objects):
            if obj.name.startswith(("terrain_", "perimeter_", "barrier_", "water_")):
                bpy.data.objects.remove(obj, do_unlink=True)
        terrain(world)
        for obj in list(ASSETS):
            if obj.name.startswith(("terrain_", "perimeter_", "barrier_")):
                uv_material(obj)
    if MODE == "watershed":
        bpy.context.preferences.filepaths.save_version = 0
        visible = [(collection, collection.hide_viewport) for collection in bpy.data.collections]
        for collection, _ in visible:
            collection.hide_viewport = False
        terrain(world, ground_only=True)
        for collection, hidden in visible:
            collection.hide_viewport = hidden
    savanna_water.rebuild(Builder, mix, ROOT, world, spring_only=MODE == "spring-ground")
elif MODE=="dens":
    sys.path.insert(0,str(ROOT/"scripts"))
    import savanna_dens
    savanna_dens.rebuild(Builder, uv_material, ROOT, json.loads(Path(INPUT[0]).read_text()))
elif MODE=="create":
    create()
    sys.path.insert(0,str(ROOT/"scripts"))
    import savanna_dens
    savanna_dens.rebuild(Builder, uv_material, ROOT, json.loads(Path(INPUT[0]).read_text()))
elif MODE!="export":
    raise ValueError("Expected create, giraffe, drinking, camp, water, watershed, spring-ground, dens, cliff-uv or export")
export()
