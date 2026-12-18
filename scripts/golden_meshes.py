"""Bake Golden Wilderness scenery pigments and canopy shadows into the source scene."""
import bpy
import numpy as np


def mix(a, b, t):
    return a + (np.asarray(b) - a) * np.asarray(t)[..., None]


def smooth(lo, hi, val):
    t = np.clip((val-lo)/(hi-lo), 0, 1)
    return t*t*(3-2*t)


def ramp(v, stops, colors):
    return np.stack([np.interp(v, stops, channel) for channel in zip(*colors)], -1)


def array(collection, key, size):
    a = np.empty((len(collection), size), dtype=np.float32)
    collection.foreach_get(key, a.ravel())
    return a


def grass_clump(obj):
    """Seven opaque, folded leaf silhouettes. The basal triangle is below ground."""
    points, faces, colors = [], [], []
    for i,(angle,h,lean,w) in enumerate(((.2,.62,.43,.103),(1.05,.48,.59,.11),
            (2.1,.77,.36,.094),(3.18,.47,.53,.108),(4.35,.61,.41,.10),
            (5.30,.38,.66,.115),(2.75,.85,.24,.088))):
        vec = np.array([np.cos(angle),np.sin(angle)])
        sideways = np.array([-vec[1],vec[0]])
        foot = vec*(.095 + .027*(i%3))
        # A slight common lean reads as wind rather than radial spikes.
        tip = foot+lean*vec+[.18,-.025]
        ridge = foot+.42*lean*vec+[.055,0]
        idx=len(points)
        for q,y,col in ((foot-w*sideways,-.035,(98,85,51)),
                        (foot+w*sideways,-.035,(132,109,62)),
                        (ridge,h*.62,(199,166,90)),(tip,h,(235,209,141))):
            points.append((q[0],-q[1],y))
            colors.append((*np.asarray(col)/255, .98))
        faces += [tuple(idx+j for j in tri) for tri in ((0,1,2),(0,2,3),(2,1,3),(1,0,3))]
    old=obj.data
    mesh=bpy.data.meshes.new("Sungrass")
    mesh.from_pydata(points,[],faces)
    mesh.update()
    mesh.materials.append(old.materials[0])
    col=mesh.color_attributes.new("Color","BYTE_COLOR","POINT")
    col.data.foreach_set("color_srgb",np.float32(colors).ravel())
    uv=mesh.uv_layers.new(name="UVMap")
    uv.data.foreach_set("uv",np.float32(np.tile([.002,.996],(len(mesh.loops),1))).ravel())
    obj.data=mesh
    if old.users==0:
        bpy.data.meshes.remove(old)


def paint(root, world):
    radius = world["grid_radius"]
    soil = np.array([p[5] for p in world["points"]]).reshape(2*radius+1, -1)
    soil = np.stack([(soil >> bit) & 255 for bit in (16, 8, 0)], -1)

    def meadow(x, z):
        u, v = np.clip(x/2+radius, 0, 2*radius-.0001), np.clip(z/2+radius, 0, 2*radius-.0001)
        i, j = u.astype(int), v.astype(int)
        ground = mix(mix(soil[j, i], soil[j, i+1], u-i),
                     mix(soil[j+1, i], soil[j+1, i+1], u-i), v-j)
        shade = np.zeros_like(x)
        for tx, tz, size, yaw in world["shade_trees"]:
            dx, dz = (x-tx)/size-1.8, (z-tz)/size+1.2
            if dx.min() > 6 or dx.max() < -6 or dz.min() > 5 or dz.max() < -5:
                continue
            # Two overlapping leaf masses thrown east of the actual trunk.
            for xo, zo, r in ((0., 0., 1.), (1.2*np.cos(yaw), 1.3*np.sin(yaw), .76)):
                d = ((dx-xo)/(4.1*r))**2 + ((dz-zo)/(2.8*r))**2
                shade = np.maximum(shade, 1-smooth(.36, 1.18, d))
        return mix(ground, [117, 120, 91], .61*shade)

    for obj in bpy.data.objects:
        if "asset" not in obj:
            continue
        name = obj["asset"]
        if name in ("lion", "lion_king"):
            continue
        if name == "grass":
            grass_clump(obj)
        mesh = obj.data
        positions = array(mesh.vertices, "co", 3)
        if name in ("acacia", "flower"):
            rest = mesh.attributes.get("Golden rest")
            if rest is None:
                rest = mesh.attributes.new("Golden rest", "FLOAT_VECTOR", "POINT")
                rest.data.foreach_set("vector", positions.ravel())
            positions = array(rest.data, "vector", 3)
        x, z, y = positions[:, 0], -positions[:, 1], positions[:, 2]
        if name == "flower":
            # Broader hooked blades read as a clump, using the same triangles.
            moved = positions.copy()
            moved[:, :2] *= (1.64+.40*smooth(0., .6, y))[:, None]
            moved[:, 0] += .13*smooth(.03, .66, y)
            mesh.vertices.foreach_set("co", moved.ravel())
        base = mesh.color_attributes.get("Albedo") or mesh.color_attributes["Color"]
        domain = base.domain
        colors = array(base.data, "color_srgb", 4)
        rgb = colors[:, :3]*255
        if base.domain == "CORNER":
            idx = np.empty(len(mesh.loops), dtype=np.int32)
            mesh.loops.foreach_get("vertex_index", idx)
        else:
            idx = np.arange(len(positions))
        px, py, pz = x[idx], y[idx], z[idx]
        lum = rgb @ [0.28, .55, .17]
        if name.startswith("terrain_"):
            ink = meadow(px, pz)
        elif name.startswith("water_"):
            ink = mix(np.array([164, 207, 170]), [64, 176, 168], colors[:, 3])
        elif name == "lakebed_0":
            # The top edge is shared by the terrain and the revealed lakebed.
            ink = mix(meadow(px,pz), [169,153,111], .64*(1-smooth(-1.12,-.72,py)))
            uv=mesh.uv_layers.active or mesh.uv_layers.new(name="UVMap")
            ids=np.array([l.vertex_index for l in mesh.loops])
            uv.data.foreach_set("uv",np.float32(np.stack((x[ids]/12,1-z[ids]/12),axis=-1)).ravel())
        elif name == "horizon":
            ink = mix(np.array([108, 151, 150]), [172, 199, 177], smooth(-.6, .7, py))
        elif name in ("acacia", "bush"):
            leaf = (rgb[:, 1] > rgb[:, 0]*.98) | (name == "bush")
            leaf_color = ramp(lum,[65, 106, 142, 180],[(67,88,77),(103,121,81),(153,155,85),(209,183,97)])
            bark = ramp(lum,[65,100,152],[(71,67,63),(110,88,68),(160,129,85)])
            ink = np.where(leaf[:,None], leaf_color, bark)
            if name=="acacia":
                # Compress crown edges inward, never past the canopy clearance envelope.
                foliage = (py>2.55) & leaf
                shape = .5+.5*np.sin(px*3.4+pz*1.18)*np.cos(pz*2.65-py*.8)
                ink = mix(ink, [211,183,103], foliage*.44*shape*smooth(3.1,4.8,py))
                ink = mix(ink, [58,83,73], foliage*.26*(1-shape))
                wedge = .5+.5*np.sin(3.4*x+1.18*z)*np.cos(2.65*z-y*.8)
                inset = .064*smooth(2.55,3.6,y)*wedge
                moved=positions.copy()
                moved[:,0]*=1-inset
                moved[:,1]*=1-inset
                moved[:,2]-=inset*1.3
                mesh.vertices.foreach_set("co", moved.ravel())
        elif name in ("grass", "flower"):
            ink = ramp(lum,[90,128,171,218,250],[(132,116,65),(179,142,64),(218,175,79),(246,209,126),(255,231,174)])
            colors[:,3] = np.minimum(.97, .49+colors[:,3]*.61)
        elif name in ("rock","ridge_rock","painted_rock","territory_stone","den") or name.startswith(("barrier_","perimeter_")):
            strata = .5+.5*np.sin(py*2.6+px*.34+pz*.19)
            warm = ramp(lum,[45,100,156,201,241],[(74,68,72),(154,105,85),(215,151,108),(242,195,147),(251,224,178)])
            ink = mix(rgb, warm, .72+.16*strata)
            if name in ("ridge_rock","rock","painted_rock"):
                # Cylindrical wrap lets each horizon of sandstone continue around corners.
                u=.5+.5*np.sin(np.arctan2(px,pz)+.55)
                v=.12+.78*(py-y.min())/max(.01,float(y.max()-y.min()))
                uv=mesh.uv_layers.active
                uv.data.foreach_set("uv", np.float32(np.stack(((12+232*u)/2048,
                                        (268+232*v)/1024),axis=1)).ravel())
            if name == "den":
                # Only the dedicated rock UV island; retain grass beds, leaves, and soil.
                uv = array(mesh.uv_layers.active.data, "uv", 2)
                ink = np.where((uv[:,0]>.5)[:,None], ink, mix(rgb, rgb*[1.08,1.07,.98],.7))
        elif name.startswith("bones_") or name == "bone":
            ink = mix(rgb, [239,213,166], .24)
        else:
            # Keep species markings, pale muzzle UVs and the den emblems intact.
            warm = np.clip(rgb * [1.06,1.04,1.] + [9,5,3],0,255)
            ink = mix(rgb, warm, .88*(1-smooth(220,253,lum)))
        colors[:, :3] = np.clip(ink/255, 0, 1)
        layer = mesh.color_attributes.get("Golden paint")
        if layer is None:
            layer = mesh.color_attributes.new("Golden paint", "BYTE_COLOR", domain)
        layer.data.foreach_set("color_srgb", colors.ravel())
        mesh.update()
        for mat in mesh.materials:
            if mat and mat.use_nodes:
                for n in mat.node_tree.nodes:
                    if n.type == "VERTEX_COLOR":
                        n.layer_name = layer.name
    image = bpy.data.images.get("surfaces.png")
    if image:
        image.filepath = "//../models/surfaces.png"
        data = (root/"assets/models/surfaces.png").read_bytes()
        image.pack(data=data, data_len=len(data))
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=str(root/"assets/blender/savanna.blend"))
