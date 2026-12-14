"""Render the actual Blender sources with studio lighting."""
import bpy
import sys
from pathlib import Path
from mathutils import Vector

root, mode, *names = sys.argv[sys.argv.index("--")+1:]
root = Path(root)
names = names or ["lion", "lioness", "elephant", "giraffe", "zebra", "acacia"]
scene = bpy.context.scene
scene.render.engine = "CYCLES"
scene.cycles.samples = 32
scene.render.resolution_x, scene.render.resolution_y = 1280, 960
scene.render.resolution_percentage = 100
scene.world.color = (.25, .25, .25)
scene.view_settings.view_transform = "AgX"
scene.render.image_settings.file_format = "PNG"
for collection in bpy.data.collections:
    collection.hide_render = False
    collection.hide_viewport = False
for obj in scene.objects:
    obj.hide_render = True
clay = bpy.data.materials.new("Clay review")
clay.diffuse_color = (.66, .66, .61, 1)
clay.use_nodes = True
clay.node_tree.nodes.get("Principled BSDF").inputs["Base Color"].default_value = (.66, .66, .61, 1)
clay.node_tree.nodes.get("Principled BSDF").inputs["Roughness"].default_value = .85
scene.view_layers[0].material_override = clay if mode=="clay" else None
bpy.ops.mesh.primitive_plane_add(size=200)
floor = bpy.context.object
floor.name = "Preview floor"
floor.data.materials.append(clay)
camera_data = bpy.data.cameras.new("Preview camera")
camera = bpy.data.objects.new("Preview camera", camera_data)
scene.collection.objects.link(camera)
scene.camera = camera
camera_data.type = "ORTHO"
for name, location, energy, size in (
    ("Key", (4,-5,8), 1200, 5), ("Fill", (-5,-2,5), 700, 5), ("Rim", (2,5,6), 1400, 4)
):
    light_data = bpy.data.lights.new(name, "AREA")
    light_data.energy, light_data.shape, light_data.size = energy, "DISK", size
    light = bpy.data.objects.new(name, light_data)
    scene.collection.objects.link(light)
    light.location = location
    light.rotation_euler = (Vector((0,0,1))-light.location).to_track_quat("-Z","Y").to_euler()
output = root/"previews"/"blender"
output.mkdir(parents=True, exist_ok=True)
for name in names:
    obj = bpy.data.objects[name]
    obj.hide_render = False
    rig = bpy.data.objects.get(obj.get("rig",""))
    if rig:
        rig.animation_data.action = None
        for bone in rig.pose.bones:
            bone.rotation_euler = (0,0,0)
            bone.rotation_quaternion = (1,0,0,0)
            bone.location = (0,0,0)
    scene.frame_set(1)
    bounds = [Vector(v) for v in obj.bound_box]
    low = Vector(tuple(min(v[i] for v in bounds) for i in range(3)))
    high = Vector(tuple(max(v[i] for v in bounds) for i in range(3)))
    target = (low+high)*.5
    camera.location = target+Vector((6,-8,3.3))
    camera.rotation_euler = (target-camera.location).to_track_quat("-Z","Y").to_euler()
    camera_data.ortho_scale = max(high.x-low.x,high.y-low.y,high.z-low.z)*1.38
    scene.render.filepath = str(output/f"{name}-{mode}.png")
    bpy.ops.render.render(write_still=True)
    obj.hide_render = True
