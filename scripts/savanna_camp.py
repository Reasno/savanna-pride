"""Weathered granite kopje with a broad continuous flank."""
import math
import random
import bpy
import bmesh
from mathutils import Vector
from quadrupeds import mix, sweep
from savanna_flora import crown, blade


def rebuild(Builder, uv_material, root, world):
    for collection in bpy.data.collections:
        collection.hide_viewport=False
    old = bpy.data.objects["den"]
    collections = list(old.users_collection)
    bpy.data.objects.remove(old, do_unlink=True)
    b = Builder()
    cx, base, cz = world["camp"]
    points = world["points"]

    def ground(x, z):
        x, z = x+cx, z+cz
        ix, iz = math.floor(x/2), math.floor(z/2)
        u, v = x/2-ix, z/2-iz
        r = world["grid_radius"]
        sample = lambda i,j: points[(j+r)*(2*r+1)+i+r][1]
        a, c = sample(ix,iz), sample(ix+1,iz+1)
        middle = sample(ix,iz+1) if v>=u else sample(ix+1,iz)
        major, minor = max(u,v), min(u,v)
        return a*(1-major)+middle*(major-minor)+c*minor-base


    def slab(x,z,radius,rise,phase):
        rings = []
        # Broad weathered terraces, with distinct strata and a shallow top.
        for j,(h,span) in enumerate(((-.18,.82),(.08,.97),(.38,.99),(.42,.93),(.72,.86),(1.,.64))):
            ring=[]
            for i in range(12):
                a=i*math.tau/12
                rough=.84+.105*math.sin(3*a+phase)+.035*math.cos(5*a-phase)
                px,pz=x+math.cos(a)*radius*span*rough+.11*h,z+math.sin(a)*radius*span*rough-.15*h
                y=ground(px,pz)+h*rise+(.12*math.sin(a+phase)*h if j>1 else 0)
                color=mix(0x736348,0xc2af85,.18+.145*j+.07*math.cos(a+phase))
                if j==3:
                    color=mix(color,0x766448,.55)
                ring.append(b.vertex((px,y,pz),color))
            rings.append(ring)
        for a,c in zip(rings,rings[1:]):
            for i in range(12):
                k=(i+1)%12
                b.face(a[i],a[k],c[k],c[i])
        b.face(*reversed(rings[0]))
        center=b.vertex((x,ground(x,z)+rise,z),0xc2af85)
        for i in range(12):
            b.face(rings[-1][i],rings[-1][(i+1)%12],center)

    # A half-open, asymmetric shelter leaves the front and meeting ground clear.
    for i,s in enumerate(world["shelter"]):
        x,z=s["offset"]
        radius=s["radius"]
        slab(x,z,radius,.58,i*.71)
    x,z=world["shelter"][0]["offset"]
    floor=ground(x,z)
    trunk=[(x+.2,floor+.55,z+.1),(x+.12,floor+1.65,z+.03),
           (x+.36,floor+2.7,z-.13),(x+.45,floor+3.35,z-.1)]
    sweep(b,trunk,[(r,r*.85) for r in (.22,.19,.145,.11)],
          lambda j,a,q:mix(0x594731,0x94805a,.43+.12*math.cos(3*a)), "root",7)
    for i,(center,radii) in enumerate(world["camp_canopies"]):
        tip=(center[0],center[1]-.3,center[2])
        b.beam(trunk[-2],tip,.12,.04,0x786343,sides=6)
        crown(b,center,radii,i*.8,0x465236,0x9aab63)
    # Dense cover behind the sheltered side, kept inside its blocking footprint.
    for i,(dx,dz) in enumerate(((-.7,-.6),(-.85,.8),(.65,.9))):
        crown(b,(x+dx,floor+.65,z+dz),(.6,.52,.55),i,0x495538,0x8f9d59)
    for i,(px,pz) in enumerate(((3.1,3.7),(4.65,3.2),(.75,5.8))):
        if px<3:
            crown(b,(px,ground(px,pz)+.56,pz),(.58,.52,.55),i+.4,0x52603a,0x91a35e)

    rock=world["camp_rock"]
    rock_points=[(p[0]-cx,p[1]-base,p[2]-cz) for p in rock["vertices"]]
    # Rock and soil meet along a widening, uneven skirt.
    deck_ids=[]
    for p in rock_points:
        stone=mix(0x8d8674,0xc6bc9f,.52+.13*math.sin(p[0]*1.3+p[2]*.8))
        rise=max(0,p[1]-ground(p[0],p[2]))
        pigment=mix(0xbaad78,stone,min(1,rise/.85))
        deck_ids.append(b.vertex(p,pigment))
    deck_first=len(b.faces)
    for face in rock["faces"]:
        b.face(*(deck_ids[i] for i in face))
    outline=[rock_points[i] for i in rock["outline"]]
    winding=sum(a[0]*c[2]-c[0]*a[2] for a,c in zip(outline,outline[1:]+outline[:1]))
    edges=[(a,c,1.5,8.) for a,c in zip(outline,outline[1:]+outline[:1])]
    wall_faces=[]
    for i,(a,c,center_x,center_z) in enumerate(edges):
        if math.hypot(a[0]-c[0],a[2]-c[2])<.001: continue
        # Bulging weathered flanks, with unequal rounded shoulders.
        length=math.hypot(a[0]-c[0],a[2]-c[2])
        direction=1 if winding>0 else -1
        outside=Vector((direction*(c[2]-a[2]),direction*(c[0]-a[0]),0))
        sections=max(2,math.ceil(length/1.4))
        for part in range(sections):
            tops=[tuple(x+(y-x)*q/sections for x,y in zip(a,c)) for q in (part,part+1)]
            rows=[]
            for t in (0.,.16,.43,.77,1.):
                col=mix(0x696c60,0xc0b59a,.22+.6*t+.09*math.sin(i*1.7+part))
                row=[]
                for j,top in enumerate(tops):
                    phase=top[0]*.73+top[2]*.49
                    offset=.12*(1-t)+(.13+.05*math.sin(phase))*math.sin(math.pi*t)
                    radial=math.hypot(top[0]-center_x,top[2]-center_z)
                    dx,dz=(top[0]-center_x)/radial,(top[2]-center_z)/radial
                    bottom=ground(top[0],top[2])-.1
                    weather=min(1,max(0,top[1]-bottom))
                    row.append(b.vertex((top[0]+dx*offset,
                        bottom+(top[1]-bottom)*t+.11*weather*math.sin(phase)*math.sin(math.pi*t),
                        top[2]+dz*offset),col))
                rows.append(row)
            for low,high in zip(rows,rows[1:]):
                wall_faces.append((len(b.faces),outside))
                b.face(low[0],low[1],high[1],high[0])

    detail_first=len(b.faces)
    def surface(x,z):
        heights=[]
        for face in rock["faces"]:
            a,c,d=(rock_points[i] for i in face)
            ux,uz=c[0]-a[0],c[2]-a[2]
            vx,vz=d[0]-a[0],d[2]-a[2]
            det=ux*vz-uz*vx
            u=((x-a[0])*vz-(z-a[2])*vx)/det
            v=(ux*(z-a[2])-uz*(x-a[0]))/det
            if u>=-.00001 and v>=-.00001 and u+v<=1.00001:
                heights.append(a[1]+u*(c[1]-a[1])+v*(d[1]-a[1]))
        return max(heights) if heights else None

    def stone_patch(points,color,lift=.025):
        heights=[surface(x,z) for x,z in points]
        if any(y is None for y in heights):
            return
        ids=[b.vertex((x,y+lift,z),color) for (x,z),y in zip(points,heights)]
        b.face(*ids)

    # Broad, broken fissures follow the actual rock face, including triangle joins.
    # Mineral flecks supply coarse texture without adding obstacles under paws.
    rng=random.Random(1807)
    fissures=[
        [(5.1,1.),(5.7,1.8),(5.05,2.4),(5.85,3.)],
        [(6.2,4.8),(6.8,5.4),(6.4,6.1)],
        [(5.45,8.1),(4.8,8.65),(4.55,9.6)],
        [(-2.8,8.6),(-1.5,9.1),(-.6,8.75),(.65,9.4),(1.5,9.15),(2.7,10.)],
        [(-2.4,12.),(-1.1,11.5),(-.3,12.1),(.9,11.7),(1.7,12.2)],
        [(-.5,9.),(-.95,10.1),(-.7,11.45)],
    ]
    for path in fissures:
        for a,c in zip(path,path[1:]):
            dx,dz=c[0]-a[0],c[1]-a[1]
            length=math.hypot(dx,dz)
            nx,nz=-dz/length,dx/length
            steps=max(2,math.ceil(length/.32))
            for part in range(steps):
                u,v=part/steps,(part+1)/steps
                width=.024+rng.random()*.02
                # Interrupted seams and varied widths avoid a drawn-line appearance.
                if rng.random()<.13:
                    continue
                p=(a[0]+dx*u,a[1]+dz*u)
                q=(a[0]+dx*v,a[1]+dz*v)
                stone_patch([(p[0]-nx*width,p[1]-nz*width),
                             (q[0]-nx*width,q[1]-nz*width),
                             (q[0]+nx*width,q[1]+nz*width),
                             (p[0]+nx*width,p[1]+nz*width)],
                            mix(0x777568,0x979481,rng.random()*.8))
    for i in range(320):
        x,z=rng.uniform(-3.8,7.8),rng.uniform(1.,13.5)
        y=surface(x,z)
        if y is None or y-ground(x,z)<.5:
            continue
        angle=rng.random()*math.tau
        size=rng.uniform(.045,.12)
        patch=[(x+math.cos(angle+j*math.tau/4)*size*rng.uniform(.65,1.35),
                z+math.sin(angle+j*math.tau/4)*size*rng.uniform(.65,1.35)) for j in range(4)]
        stone_patch(patch,mix(0x858373,0xb8b3a0,rng.random()),.032)

    floor_first=len(b.faces)
    def pad(x,z,rx,rz,color,level=.07):
        # Subdivide along the terrain's diagonal so the soil never cuts through it.
        rim=[(x+rx*math.cos(i*math.tau/32)*(1+.07*math.sin(i*math.tau/32*3+.7)),
              z+rz*math.sin(i*math.tau/32)*(1+.07*math.sin(i*math.tau/32*3+.7))) for i in range(32)]
        def clip(poly):
            for a,c in zip(rim,rim[1:]+rim[:1]):
                signed=lambda p:(c[0]-a[0])*(p[1]-a[1])-(c[1]-a[1])*(p[0]-a[0])
                result=[]
                for p,q in zip(poly,poly[1:]+poly[:1]):
                    dp,dq=signed(p),signed(q)
                    if dp>=0: result.append(p)
                    if (dp>=0)!=(dq>=0):
                        t=dp/(dp-dq)
                        result.append((p[0]+(q[0]-p[0])*t,p[1]+(q[1]-p[1])*t))
                poly=result
                if not poly: break
            return poly
        for ix in range(math.floor((x-rx)*2),math.ceil((x+rx)*2)):
            for iz in range(math.floor((z-rz)*2),math.ceil((z+rz)*2)):
                corners=((ix*.5,iz*.5),(ix*.5,(iz+1)*.5),
                         ((ix+1)*.5,(iz+1)*.5),((ix+1)*.5,iz*.5))
                for order in ((0,2,1),(0,3,2)):
                    poly=clip([corners[i] for i in order])
                    if len(poly)<3: continue
                    ids=[]
                    for px,pz in poly:
                        fade=((px-x)/rx)**2+((pz-z)/rz)**2
                        pigment=mix(color,0xc0b47a,fade*.33)
                        ids.append(b.vertex((px,ground(px,pz)+level,pz),pigment))
                    b.face(*reversed(ids))
    pad(-1.6,.4,1.15,.8,0xc4b27b)
    pad(1.65,.35,1.05,.72,0xb6a16b)
    pad(-1.35,2.15,.75,.65,0xa79562)
    # Flattened dry grass beds; short broad ribbons read at handheld resolution.
    for bed,(x,z) in enumerate(((-1.6,.4),(1.65,.35),(-1.35,2.15))):
        for i in range(13):
            a=i*2.4
            px,pz=x+math.cos(a)*(.25+.04*i),z+math.sin(a)*(.2+.023*i)
            y=ground(px,pz)+.085
            dx,dz=.23*math.cos(a+.7),.23*math.sin(a+.7)
            w=.045
            ids=[b.vertex(p,0xc6b478) for p in ((px-dx-w,y,pz-dz),
                 (px+dx-w,y,pz+dz),(px+dx+w,y,pz+dz),(px-dx+w,y,pz-dz))]
            b.face(*ids)
    # Root clusters and grasses soften the rock feet without blocking routes.
    for i in range(18):
        a=i*math.tau/18
        px,pz=math.cos(a)*6.7,1.5+math.sin(a)*4.8
        if pz<-.5: continue
        for j in range(3):
            start=len(b.vertices)
            blade(b,a+j*.9,.28+.09*(i%3),.13,.06,px,pz)
            for k in range(start,len(b.vertices)):
                # Builder stores Blender coordinates; height is its third axis.
                bx,by,bz=b.vertices[k]
                b.vertices[k]=(bx,by,bz+ground(bx,-by))
    obj=b.object("den",smooth=False)
    # Open ground overlays always face upward, independently of closed rock normals.
    for face in obj.data.polygons:
        if (face.index>=detail_first or deck_first<=face.index<deck_first+len(rock["faces"])) and face.normal.z<0:
            face.flip()
    obj.data.update()
    for index,outside in wall_faces:
        face=obj.data.polygons[index]
        if face.normal.dot(outside)<0:
            face.flip()
    obj.data.update()
    # Shared vertices give the weathered shoulders continuous rounded normals.
    bm=bmesh.new()
    bm.from_mesh(obj.data)
    bmesh.ops.remove_doubles(bm,verts=list(bm.verts),dist=.00001)
    bm.to_mesh(obj.data)
    bm.free()
    for face in obj.data.polygons:
        if deck_first<=face.index<floor_first:
            face.use_smooth=True
    obj.data.update()
    for collection in list(obj.users_collection):
        collection.objects.unlink(obj)
    for collection in collections:
        collection.objects.link(obj)
    obj["floor_first_face"]=floor_first
    uv_material(obj)
    # Project rock across its actual size instead of many tiny UV islands.
    # The atlas stays shared; plants and resting ground retain their materials.
    uv=obj.data.uv_layers.active
    for face in obj.data.polygons:
        if not deck_first<=face.index<floor_first:
            continue
        n=face.normal
        for li in face.loop_indices:
            x,neg_z,y=obj.data.vertices[obj.data.loops[li].vertex_index].co
            z=-neg_z
            if abs(n.z)>.65:
                u,v=(x+5.5)/15.,(z+1.)/16.
            elif abs(n.x)>abs(n.y):
                u,v=(z+1.)/16.,(y+.2)/6.
            else:
                u,v=(x+5.5)/15.,(y+.2)/6.
            u,v=max(0,min(1,u)),max(0,min(1,v))
            uv.data[li].uv=((12+u*232)/1024,1-(2+(12+(1-v)*232)/256)/4)
    obj["description"]="Weathered granite kopje, continuous flank, acacia shade and open resting ground"
    bpy.context.preferences.filepaths.save_version=0
    bpy.context.scene.render.filepath="//render/"
    bpy.ops.wm.save_as_mainfile(filepath=str(root/"assets/blender/savanna.blend"),check_existing=False)
