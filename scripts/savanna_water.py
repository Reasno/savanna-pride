"""Author both pools at their rainy-season level against the terrain grid."""
import bpy

RISE = (0.12, 0.10)


def rebuild(Builder, mix, root, world, *, spring_only=False):
    points = world["points"]
    radius = world["grid_radius"]
    waters = [Builder(), Builder()]
    lakebed = Builder()

    def point(x, z):
        return points[(z + radius) * (2 * radius + 1) + x + radius]

    def clip(tri, level):
        out = []
        for a, b in zip(tri, tri[1:] + tri[:1]):
            if a[1] < level:
                out.append(a[:3])
            if (a[1] < level) != (b[1] < level):
                if (a[0], a[2]) > (b[0], b[2]):
                    a, b = b, a
                t = (level - a[1]) / (b[1] - a[1])
                out.append([a[i] + (b[i] - a[i]) * t for i in range(3)])
        return out

    for z in range(-radius, radius):
        for x in range(-radius, radius):
            corners = [point(x, z), point(x, z + 1),
                       point(x + 1, z + 1), point(x + 1, z)]
            levels = [p[6] for p in corners if p[6] is not None]
            if not levels:
                continue
            pool = 1 if levels[0] > 0 else 0
            if spring_only and pool != 1:
                continue
            level = levels[0] + RISE[pool]
            builder = waters[pool]
            for face in ((0, 1, 2), (0, 2, 3)):
                if pool == 0:
                    # Fill the terrain removed below the original waterline.
                    # Its height stays identical to the collision triangles.
                    dry_bed = clip([corners[i] for i in face], levels[0])
                    ids = [lakebed.vertex(p, 0xb69a70) for p in dry_bed]
                    for i in range(1, len(ids) - 1):
                        lakebed.face(ids[0], ids[i], ids[i + 1])
                wet = clip([corners[i] for i in face], level)
                ids = []
                for p in wet:
                    depth = min(1, max(0, (level - p[1]) / .4))
                    ids.append(builder.vertex((p[0], level, p[2]),
                        mix(0x849881, 0x488980, depth), alpha=depth))
                for i in range(1, len(ids) - 1):
                    builder.face(ids[0], ids[i], ids[i + 1])
    for i, builder in enumerate(waters):
        if spring_only and i != 1:
            continue
        old = bpy.data.objects.get(f"water_{i}")
        if old:
            bpy.data.objects.remove(old, do_unlink=True)
        obj = builder.object(f"water_{i}", smooth=False)
        obj["collision_heightfield"] = True
        obj["seasonal_rise"] = RISE[i]
        if spring_only:
            # Follow the same palette as the spring in the landscape paint pass.
            base = obj.data.color_attributes["Color"]
            paint = obj.data.color_attributes.new(name="Golden paint", type="BYTE_COLOR", domain="POINT")
            for color, src in zip(paint.data, base.data):
                alpha = src.color_srgb[3]
                paint_rgb = tuple((a + (b - a) * alpha) / 255 for a, b in zip((164, 207, 170), (64, 176, 168)))
                color.color_srgb = (*paint_rgb, alpha)
            bpy.ops.wm.save_as_mainfile(filepath=str(root / "assets/blender/savanna.blend"))
            return
    old = bpy.data.objects.get("lakebed_0")
    if old:
        bpy.data.objects.remove(old, do_unlink=True)
    obj = lakebed.object("lakebed_0", smooth=False)
    assert all(face.normal.z > 0 for face in obj.data.polygons), "Lakebed faces must point upward"
    obj["collision_heightfield"] = True
    bpy.ops.wm.save_as_mainfile(filepath=str(root / "assets/blender/savanna.blend"))
