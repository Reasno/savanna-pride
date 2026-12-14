"""Terrain-fitted meadow, mossy river stone and weathered sandstone den floors."""
import math
import bpy


def rebuild(Builder, uv_material, root, world):
    points = world["points"]

    def ground(x, z):
        ix, iz = math.floor(x / 2), math.floor(z / 2)
        u, v = x / 2 - ix, z / 2 - iz
        r = world["grid_radius"]
        sample = lambda i, j: points[(j + r) * (2*r+1) + i + r][1]
        a, c = sample(ix, iz), sample(ix + 1, iz + 1)
        middle = sample(ix, iz + 1) if v >= u else sample(ix + 1, iz)
        return a * (1 - max(u, v)) + middle * abs(u - v) + c * min(u, v)

    def clip(poly, rim):
        for a, c in zip(rim, rim[1:] + rim[:1]):
            signed = lambda p: (c[0]-a[0])*(p[1]-a[1]) - (c[1]-a[1])*(p[0]-a[0])
            result = []
            for p, q in zip(poly, poly[1:] + poly[:1]):
                dp, dq = signed(p), signed(q)
                if dp >= 0:
                    result.append(p)
                if (dp >= 0) != (dq >= 0):
                    t = dp / (dp - dq)
                    result.append((p[0]+(q[0]-p[0])*t, p[1]+(q[1]-p[1])*t))
            poly = result
            if not poly:
                break
        return poly

    # Large motifs read at 640x480; the thin overlays do not alter collision.
    styles = [(4.8, 3.8, 11, 0xc5ad63), (4.2, 4.6, 8, 0x92a58a), (4.9, 3.9, 8, 0xc59a78)]
    for index, ((cx, cz), (rx, rz, tile, color)) in enumerate(zip(world["rival_dens"], styles)):
        name = f"rival_den_ground_{index}"
        if name in bpy.data.objects:
            bpy.data.objects.remove(bpy.data.objects[name], do_unlink=True)
        b = Builder()
        rim = []
        for i in range(24):
            angle = i * math.tau / 24
            rough = 1 + .035 * math.sin(3 * angle + index)
            rim.append((cx + rx * math.cos(angle) * rough, cz + rz * math.sin(angle) * rough))

        def vertex(x, z, pigment=color, lift=.045):
            radius = math.hypot((x-cx)/rx, (z-cz)/rz)
            alpha = max(0., min(1., (1.035-radius)/.24))
            # Flattened golden grass, moss islands, or broad sandstone strata.
            wave = math.sin((x-cx)*1.3 + math.sin((z-cz)*1.1))
            if index == 1:
                weight = .5 + .5 * math.sin((x-cx)*1.1) * math.cos((z-cz)*1.2)
                pigment = 0x738b60 if weight > .67 else 0xb3b49b
            elif index == 2:
                pigment = 0xbd9274 if wave < -.4 else 0xd1ad87
            channels = [max(0, min(255, round(((pigment >> s) & 255) * (1+.035*wave)))) for s in (16,8,0)]
            return b.vertex((x, ground(x,z)+lift, z),
                            sum(c << s for c,s in zip(channels,(16,8,0))), alpha=alpha)

        # Grid boundaries and diagonals match the terrain exactly, including slopes.
        for ix in range(math.floor((cx-rx*1.04)/2), math.ceil((cx+rx*1.04)/2)):
            for iz in range(math.floor((cz-rz*1.04)/2), math.ceil((cz+rz*1.04)/2)):
                corners = [(ix*2,iz*2), ((ix+1)*2,iz*2),
                           ((ix+1)*2,(iz+1)*2), (ix*2,(iz+1)*2)]
                for order in ((0,1,2),(0,2,3)):
                    # Subdivision improves edge blending without crossing terrain faces.
                    a,c,d = [corners[i] for i in order]
                    for row in range(4):
                        for col in range(4-row):
                            point = lambda u,v: (a[0]+(c[0]-a[0])*u/4+(d[0]-a[0])*v/4,
                                                 a[1]+(c[1]-a[1])*u/4+(d[1]-a[1])*v/4)
                            tris = [[point(row,col),point(row+1,col),point(row,col+1)]]
                            if row+col < 3:
                                tris.append([point(row+1,col),point(row+1,col+1),point(row,col+1)])
                            for tri in tris:
                                poly = clip(tri, rim)
                                if len(poly) >= 3:
                                    b.face(*(vertex(x,z) for x,z in reversed(poly)))
        detail_first = len(b.faces)
        if index == 2:
            # Wide broken fissures provide a readable stone landmark under the circle.
            for path in [
                [(-3.4,-1.7),(-1.8,-1.1),(-.6,-1.55),(.7,-.75),(2.9,-.4)],
                [(-.6,-1.55),(-.2,.1),(-.85,1.4),(-.45,2.6)],
                [(-.85,1.4),(1.1,1.85),(2.8,1.2)],
            ]:
                for a,c in zip(path,path[1:]):
                    dx,dz = c[0]-a[0],c[1]-a[1]
                    length = math.hypot(dx,dz)
                    nx,nz = -dz/length*.055,dx/length*.055
                    strip = [(cx+a[0]-nx,cz+a[1]-nz),(cx+c[0]-nx,cz+c[1]-nz),
                             (cx+c[0]+nx,cz+c[1]+nz),(cx+a[0]+nx,cz+a[1]+nz)]
                    for ix in range(math.floor((cx-rx)/2),math.ceil((cx+rx)/2)):
                        for iz in range(math.floor((cz-rz)/2),math.ceil((cz+rz)/2)):
                            corners = [(ix*2,iz*2),((ix+1)*2,iz*2),
                                       ((ix+1)*2,(iz+1)*2),(ix*2,(iz+1)*2)]
                            for order in ((0,1,2),(0,2,3)):
                                poly = clip(clip(strip,[corners[i] for i in order]),rim)
                                if len(poly) >= 3:
                                    b.face(*(b.vertex((x,ground(x,z)+.065,z),0x896f59)
                                             for x,z in reversed(poly)))
        obj = b.object(name, smooth=False)
        for face in obj.data.polygons:
            if face.normal.z < 0:
                face.flip()
        obj.data.update()
        uv_material(obj)
        # Continuous top-down UVs show one coherent material rather than tiny islands.
        uv = obj.data.uv_layers.active
        for face in obj.data.polygons:
            for li in face.loop_indices:
                if face.index >= detail_first:
                    uv.data[li].uv = (.004,.996)
                    continue
                x, neg_z, _ = obj.data.vertices[obj.data.loops[li].vertex_index].co
                u, v = (x-cx+rx*1.04)/(rx*2.08), (-neg_z-cz+rz*1.04)/(rz*2.08)
                uv.data[li].uv = ((tile%4+(12+u*232)/256)/4,
                                 1-(tile//4+(12+v*232)/256)/4)
        obj["description"] = ["Flattened golden meadow", "Mossy river stone", "Weathered sandstone slab"][index]
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=str(root/"assets/blender/savanna.blend"), check_existing=False)
