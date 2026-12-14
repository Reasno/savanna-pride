"""Field-guide animal sculptures. Coordinates: x lateral, y up, z cranial.

Each skeleton is fitted to shoulder, olecranon, stifle, hock and toe
landmarks. Cross sections follow the axis of each anatomical structure.
"""
import math
import json
from pathlib import Path
import bpy
from mathutils import Vector
from mathutils.kdtree import KDTree

TAU = math.tau
V = Vector

# shoulder height, croup height, fore/hind z, rib breadth, rib depth,
# neck attachment under skull, base coat, ventral coat, leg x, family.
SPEC = {
    "lion":    (1.50,1.42,.65,-.80,.43,.49,(0,1.83,1.15),0xd49b54,0xf0d6a4,.30,"cat"),
    "lioness": (1.43,1.38,.65,-.81,.37,.46,(0,1.72,1.17),0xd8a264,0xf3dcb1,.275,"cat"),
    "cub":     (1.22,1.23,.57,-.63,.39,.42,(0,1.53,.92),0xd9a664,0xf0d8a8,.265,"cat"),
    "hyena":   (1.23,.94,.58,-.65,.37,.43,(0,1.31,.91),0xb59761,0xd9bc8d,.26,"hound"),
    "gazelle": (1.38,1.35,.50,-.61,.245,.30,(0,1.91,.81),0xd39851,0xffefd0,.173,"antelope"),
    "zebra":   (1.57,1.54,.63,-.70,.395,.49,(0,2.13,.97),0xf1eada,0xfaf3e1,.268,"equid"),
    "giraffe": (2.83,2.44,.70,-.91,.51,.60,(0,4.73,1.40),0xe4bf84,0xf8dbaf,.32,"giraffid"),
    "buffalo": (1.54,1.34,.63,-.72,.54,.53,(0,1.42,1.03),0x645a4a,0x89785e,.34,"bovid"),
    "warthog": (.92,.80,.48,-.65,.38,.34,(0,.80,.87),0x957662,0xb49a7f,.25,"suid"),
    "elephant":(2.50,2.54,.92,-1.10,.86,.86,(0,2.43,1.44),0x9d988c,0xb9ae9e,.555,"elephant"),
}

def mix(a,b,t):
    t=max(0,min(1,t))
    return sum(round(((a>>k)&255)*(1-t)+((b>>k)&255)*t)<<k for k in (0,8,16))

def xyz(p):
    return V((p[0],-p[2],p[1]))

def sweep(b, path, radii, pigment, joints, n=10, axis=(1,0,0), contour=None):
    """Construct smoothly turning closed quad lofts, without joint spheres."""
    path=list(map(V,path))
    rows=[]
    for j,(p,(rx,ry)) in enumerate(zip(path,radii)):
        tangent=(path[min(j+1,len(path)-1)]-path[max(0,j-1)]).normalized()
        e=V(axis)
        if abs(e.dot(tangent))>.95:
            e=V((0,1,0)) if abs(tangent.y)<.9 else V((0,0,1))
        e=(e-e.dot(tangent)*tangent).normalized()
        f=tangent.cross(e).normalized()
        ring=[]
        weight=joints if isinstance(joints,str) else joints[j]
        for i in range(n):
            a=TAU*i/n
            delta=e*(rx*math.cos(a))+f*(ry*math.sin(a))
            q=p+delta if contour is None else contour(j,a,p,delta)
            color=pigment(j,a,q) if callable(pigment) else pigment
            ring.append(b.vertex(q,color,*((weight,) if isinstance(weight,str) else weight)))
        rows.append(ring)
    for a,c in zip(rows,rows[1:]):
        for i in range(n):
            b.face(a[i],a[(i+1)%n],c[(i+1)%n],c[i])
    b.face(*reversed(rows[0]))
    b.face(*rows[-1])

def lobe(b,center,size,color,bone,n=10):
    b.oval(center,size,color,bone,4,n)

def taper(b,pts,r,color,bone,n=8,axis=(1,0,0)):
    sweep(b,pts,[(v,v) if isinstance(v,(int,float)) else v for v in r],color,bone,n,axis)

def skeleton(name, fit=None):
    shoulder,croup,front,rear,width,depth,head,_,_,stance,family=SPEC[name]
    head=V(head)
    fore=V((0,shoulder,front)); hind=V((0,croup,rear))
    if fit:
        fore,hind,head=fit["body"]
    mid=hind.lerp(fore,.43)
    verts=[("root",hind,hind+V((0,.25,0)),None),
           ("loin",hind,mid,"root"),("ribs",mid,fore,"loin"),
           ("neck",fore,head,"ribs"),("skull",head,head+V((0,.03,.30)),"neck"),
           ("jaw",head+V((0,-.07,.10)),head+V((0,-.20,.51)),"skull")]
    t0=hind+V((0,.03,-.22))
    if family=="cat":
        tail=[t0,t0+V((.025,-.23,-.42)),t0+V((.09,-.55,-.89)),t0+V((.21,-.59,-1.36)),t0+V((.28,-.39,-1.60))]
    elif family=="suid":
        tail=[t0,t0+V((.03,.13,-.23)),t0+V((.06,.40,-.40)),t0+V((.11,.54,-.45)),t0+V((.13,.60,-.42))]
    else:
        tail=[t0,t0+V((.01,-.14*croup,-.22)),t0+V((.04,-.36*croup,-.34)),t0+V((.08,-.60*croup,-.39)),t0+V((.09,-.69*croup,-.40))]
    if fit:
        tail=fit["tail"]
    for i in range(4):
        verts.append((f"tail{i}",tail[i],tail[i+1],"loin" if i==0 else f"tail{i-1}"))
    legs=[]
    for is_front in (True,False):
        for sign in (-1,1):
            h=shoulder if is_front else croup
            z=front if is_front else rear
            # Elbow behind the shoulder, stifle in front of the hip, hind
            # cannon sloping forward from the calcaneus to the toes.
            if is_front:
                chain=[(h,z),(.66*h,z-.205*h),(.245*h,z+.040*h),(.092*h,z+.10*h)]
            else:
                chain=[(h,z),(.64*h,z+.245*h),(.29*h,z-.17*h),(.092*h,z-.055*h)]
            if family=="elephant":
                chain=[(h,z),(.60*h,z+(-.095 if is_front else .12)*h),(.23*h,z+(.01 if is_front else -.06)*h),(.085*h,z+.015*h)]
            elif family=="giraffid":
                # Long load-bearing forelegs and a modest hind stifle/hock bend.
                # The lower foreleg remains beneath the shoulder at rest.
                if is_front:
                    chain=[(h,z),(.76*h,z-.040*h),(.30*h,z+.015*h),(.092*h,z+.028*h)]
                else:
                    chain=[(h,z),(.72*h,z+.090*h),(.29*h,z-.060*h),(.092*h,z+.008*h)]
            points=[V((sign*stance*(.87 if i==0 else 1),y,zz)) for i,(y,zz) in enumerate(chain)]
            toe=points[-1]+V((0,-.04*h,.14*h))
            label=("F" if is_front else "H")+("L" if sign<0 else "R")
            if fit:
                points,toe=fit["legs"][label]
            joints=[label+s for s in ("_upper","_lower","_cannon","_foot")]
            for i,(a,c) in enumerate(zip(points,points[1:]+[toe])):
                verts.append((joints[i],a,c,("ribs" if is_front else "loin") if not i else joints[i-1]))
            legs.append((is_front,sign,points,toe,joints))
    rig=bpy.data.objects.new(name+" rig",bpy.data.armatures.new(name+" armature"))
    bpy.context.collection.objects.link(rig)
    bpy.context.view_layer.objects.active=rig
    rig.select_set(True)
    bpy.ops.object.mode_set(mode="EDIT")
    for key,a,c,parent in verts:
        bone=rig.data.edit_bones.new(key)
        bone.head,bone.tail=xyz(a),xyz(c)
        if parent:
            bone.parent=rig.data.edit_bones[parent]
    bpy.ops.object.mode_set(mode="OBJECT")
    rig.select_set(False)
    rig.show_in_front=True
    return rig,legs,tail

def barrel(b,name,legs,tail):
    sh,cr,fr,rr,w,d,head,fur,belly,stance,fam=SPEC[name]
    cat=fam=="cat"
    # Pelvis, inguinal tuck, belly, rib basket, withers and brisket.
    ts=[-.25,-.13,.02,.20,.36,.52,.68,.83,1.,1.12,1.20]
    breadth=[.18,.73,1.03,1.02,.85,.93,1.08,1.12,.98,.70,.24]
    dorsal=[.22,.63,.95,.91,.84,.88,.98,1.03,.98,.73,.33]
    ventral=[.23,.68,.87,.68,.62,.84,1.10,1.23,1.20,.96,.43]
    if fam in ("bovid","suid","elephant","equid","giraffid"):
        ventral=[.36,.71,.95,.94,.92,1.04,1.14,1.16,1.09,.86,.42]
    sections=[]
    for j,t in enumerate(ts):
        axis=cr+(sh-cr)*t-.17*d
        sections.append((0,axis+(dorsal[j]-ventral[j])*d*.5,rr+(fr-rr)*t))
    def coat(j,a,p):
        vent=max(0,-math.sin(a))
        dorsal=max(0,math.sin(a))
        hue=mix(fur,belly,vent**2*.87)
        hue=mix(hue,0x75583f,dorsal**4*(.22 if cat else .12))
        if fam=="antelope":
            hue=mix(hue,0x4c3928,math.exp(-((math.sin(a)+.33)/.16)**2)*.91)
        if name=="cub":
            hue=mix(hue,0x997347,.36*max(0,math.sin(2.75*j+8*a))**3)
        return hue
    weights=[("loin","ribs",max(0,min(1,(.78-t)/.57))) for t in ts]
    sweep(b,sections,[(w*br,d*(hi+lo)/2) for br,hi,lo in zip(breadth,dorsal,ventral)],coat,weights,20 if cat else 14)
    neckbase=V((0,sh+.03,fr-.23)); end=V(head)
    neck_width={"cat":.71,"hound":.79,"antelope":.51,"equid":.73,"bovid":.86,"suid":.90,"giraffid":.60,"elephant":.87}[fam]
    neckshape=[(1.02,1.00),(.99,1.15),(.85,1.07),(.69,.88),(.66,.72)]
    sweep(b,[neckbase.lerp(end,t) for t in (0,.22,.50,.78,1.0)],
          [(a*w*neck_width,c*d*(.60 if fam=="giraffid" else .84)) for a,c in neckshape],
          lambda j,a,p:mix(fur,belly,max(0,-math.sin(a))*.48),
          ["ribs",("ribs","neck",.45),"neck",("neck","skull",.8),"skull"],16 if cat else 12)
    for fore,side,points,toe,joints in legs:
        h=points[0].y
        # Each leg is a single continuous weighted surface: bulky proximal
        # muscles taper through the tendon to the wrist/hock and pastern.
        if fam=="elephant": width,deep=.39,.46
        elif cat: width,deep=(.197,.29) if fore else (.227,.335)
        elif fam=="antelope": width,deep=.101,.165
        elif fam=="giraffid": width,deep=(.135,.205) if fore else (.155,.235)
        elif fam=="suid": width,deep=.137,.193
        else: width,deep=w*.43,w*.63
        thick=.70 if fam=="elephant" else .29 if fam in ("antelope","giraffid","equid") else .41
        a,k,hock,ankle=points
        start=a+V((-side*width*.26,.11*h,-.045*h))
        path=[start,a,a.lerp(k,.28),a.lerp(k,.70),k,k.lerp(hock,.28),k.lerp(hock,.73),hock,hock.lerp(ankle,.56),ankle]
        radii=[(.40,.50),(.89,.95),(1,1.08),(.78,.83),(.63,.59),(.63,.62),(thick,thick*.89),(thick*1.08,thick*1.08),(thick*.86,thick*.79),(thick*.98,thick*.94)]
        upper,lower,cannon,foot=joints
        sweep(b,path,[(u*width,v*deep) for u,v in radii],
              lambda j,a,p:mix(fur,belly,.13+.21*max(0,-side*math.cos(a))),
              [(upper,"ribs" if fore else "loin",.45),upper,upper,(upper,lower,.83),(upper,lower,.45),lower,lower,(lower,cannon,.47),cannon,(cannon,foot,.55)],14 if cat else 10)
        z=ankle.z; x=ankle.x
        fx=width*(.82 if cat else .93 if fam=="elephant" else .61)
        fl=(.29 if cat else .39 if fam=="elephant" else width*1.45)
        ht=ankle.y
        # Sole edge is level. Rounded paws, single equid hoof, cloven hooves,
        # and the elephant's padded column each have a different toe line.
        split=fam in ("antelope","giraffid","bovid","suid")
        for s in ((-1,1) if split else (0,)):
            col=fur if cat or fam in ("elephant","hound") else 0x554b40
            rx=fx*(.48 if split else 1)
            xc=x+s*fx*.48
            cent=[(xc,ht*t,z+fl*k) for k,t in ((-.34,.77),(-.11,.90),(.24,.78),(.67,.57),(.97,.44))]
            b.tube(cent,[(rx*q,ht*o) for q,o in ((.49,.47),(.82,.84),(1,.76),(.88,.55),(.40,.36))],col,12 if cat else 8,foot)
        if cat or fam=="elephant":
            for digit in (-1,0,1):
                cx=x+digit*fx*.48
                cz=z+fl*(.77+.12*(not digit))
                lobe(b,(cx,ht*.47,cz),(fx*.31,ht*.43,fl*.24),mix(fur,belly,.24) if cat else 0xb8aa92,foot,8)
    tailrad=.076 if cat else w*.155
    curve=[]; radii=[]; tail_weights=[]
    for j in range(4):
        a,p,q,c=[tail[min(4,max(0,i))] for i in (j-1,j,j+1,j+2)]
        for i in range(4):
            t=i/4
            curve.append(.5*(2*p+(q-a)*t+(2*a-5*p+4*q-c)*t*t+(3*p-a-3*q+c)*t**3))
            radii.append(tailrad*(1-.64*(j+t)/4))
            tail_weights.append((f"tail{j}",f"tail{min(j+1,3)}",1-.5*t) if j<3 else "tail3")
    taper(b,curve+[tail[-1]],radii+[tailrad*.34],fur,tail_weights+["tail3"],10)
    direction=(tail[-1]-tail[-2]).normalized()
    taper(b,[tail[-2].lerp(tail[-1],t) for t in (.30,.60,.85,1.)]+[tail[-1]+direction*t for t in (.08,.16)],
          [tailrad*.48,tailrad*.85,(tailrad*1.25,tailrad*1.38),(tailrad*1.34,tailrad*1.46),tailrad*.92,tailrad*.12],mix(fur,0x2c241f,.82),"tail3",12)

def ear(b,origin,side,w,h,color,bone="skull",pointed=False):
    """A cupped pinna with a rolled rim and darker recessed concha."""
    o=V(origin); rows=[]
    for factor,depth in ((.65,-.069),(1.,-.002),(.80,.042),(.54,.009)):
        row=[]
        for i in range(14):
            a=TAU*i/14; u=math.cos(a); v=math.sin(a)
            dx=w*u*(1-(.52 if pointed else .11)*max(0,v))
            q=o+V((side*(dx+.28*h*v)*factor,h*v*factor,depth-.21*dx))
            row.append(b.vertex(q,color if len(rows)<2 else mix(color,0x4f3933,.30 if len(rows)==2 else .68),bone))
        rows.append(row)
    for p,q in zip(rows,rows[1:]):
        for i in range(14):
            b.face(p[i],p[(i+1)%14],q[(i+1)%14],q[i])
    b.face(*reversed(rows[0])); b.face(*rows[-1])

def eye(b,center,side,w,h,slant,fur,cat=False,surface=None):
    """An almond lid surrounding a round iris and a separate catchlight."""
    o=V(center); across=V((side,0,-slant)).normalized()
    outward=V((side*slant,0,1)).normalized(); up=V((0,1,0))
    def point(x,y,d):
        q=o+across*(x*w)+up*(y*h+x*.12*h)+outward*d
        if surface: q.z=surface(q.x,q.y)+d
        return q
    rings=[]
    for size,depth in ((1.62,.0018),(1.28,.005),(1.05,.007),(.86,.010)):
        ids=[]
        for i in range(24):
            a=TAU*i/24; v=math.sin(a)
            col=(mix(fur,0xe4cd9d,.30*max(0,-v)) if size>1.5 else
                 mix(0x946e43,0xe8d6ae,max(0,-v)) if size>1.2 else
                 0x483426 if size>1.0 else 0x544536)
            ids.append(b.vertex(point(math.cos(a)*size,v*size*(1-.38*abs(math.cos(a))),depth),col,"skull"))
        rings.append(ids)
    for p,q in zip(rings,rings[1:]):
        for i in range(24): b.face(p[i],p[(i+1)%24],q[(i+1)%24],q[i])
    iris=[]
    for scale,depth in ((1,.013),(.82,.017),(.45,.020),(.40,.022)):
        row=[]
        for i in range(24):
            a=i*TAU/24
            col=(0x6c532c if scale==1 else mix(0x976c30,0xe6b75a,(1-math.sin(a))*.5) if scale>.46 else 0x261f1a)
            row.append(b.vertex(point(-.10+.45*scale*math.cos(a),.027+.84*scale*math.sin(a),depth),col,"skull"))
        iris.append(row)
    for p,q in zip([rings[-1]]+iris,iris):
        for i in range(24): b.face(p[i],p[(i+1)%24],q[(i+1)%24],q[i])
    b.face(*iris[-1])
    glint=[point(x,y,.027) for x,y in ((-.36,.34),(-.19,.37),(-.20,.17),(-.31,.14))]
    b.face(*(b.vertex(p,0xffedc8,"skull") for p in glint))
    if cat:
        for k,(u,v) in enumerate(((-.94,-.10),(-1.02,-.42),(-1.04,-.82),(-1.16,-1.28))):
            if not k: prev=(u,v); continue
            uu,vv=prev
            b.face(*(b.vertex(point(x,y,.004),mix(0x654d35,fur,(k-1)*.37),"skull") for x,y in
                     ((uu-.07,vv),(uu+.085,vv),(u+.07,v),(u-.05,v))))
            prev=(u,v)

def cat_face(b,name):
    head=V(SPEC[name][6]); fur=SPEC[name][7]; cub=name=="cub"
    size=1.17 if cub else .94 if name=="lioness" else 1.
    def p(x,y,z): return head+size*V((x,y,z))
    # Broad zygomatic arch, brow ridge and a graduated stop into the short nose.
    sections=json.loads((Path(__file__).resolve().parents[1]/"assets/models/skull-profile.json").read_text())
    def shade(j,a):
        base=mix(fur,0xf1d5a2,.71*max(0,-math.sin(a))**1.4)
        base=mix(base,0x845e38,.26*max(0,math.sin(a))**3*(.45+.55*j/8))
        return base
    def brow(x,y,z):
        # The supraorbital ridge and the under-eye shelf are part of the skull.
        def hump(cx,cy,cz,wx,wy,wz):
            return math.exp(-(((abs(x)-cx)/wx)**2+((y-cy)/wy)**2+((z-cz)/wz)**2))
        return .052*hump(.235,.208,.343,.18,.086,.23)+.029*hump(.262,.054,.363,.14,.064,.19)
    refined=[]
    for row,nxt in zip(sections,sections[1:]):
        for t in (0,.25,.50,.75):
            refined.append(tuple(v+(w-v)*t for v,w in zip(row,nxt)))
    refined.append(sections[-1])
    rings=[]
    b.skull_first_vertex=len(b.vertices)
    for j,(z,cy,rx,ry) in enumerate(refined):
        band=[]
        for i in range(48):
            a=i*TAU/48; x=rx*math.cos(a); y=cy+ry*math.sin(a)
            mask=math.exp(-(((abs(x)-.223)/.11)**2+((y-.12)/.11)**2+((z-.34)/.17)**2))
            shelf=math.exp(-(((abs(x)-.239)/.14)**2+((y-.044)/.067)**2+((z-.39)/.16)**2))
            bridge=math.exp(-((x/.13)**2+((z-.42)/.23)**2))*max(0,math.sin(a))
            c=mix(mix(mix(shade(j/4,a),0x87663d,.36*mask),0xf2d9ac,.69*shelf),0xbe8548,.52*bridge)
            band.append(b.vertex(p(x,y,z+brow(x,y,z)),c,"skull"))
        rings.append(band)
    for u,v in zip(rings,rings[1:]):
        for i in range(48): b.face(u[i],u[(i+1)%48],v[(i+1)%48],v[i])
    b.face(*reversed(rings[0])); b.face(*rings[-1])
    b.skull_end=len(b.faces)
    def surface(wx,wy):
        x=wx/size; y=(wy-head.y)/size
        near=None
        for z,cy,rx,ry in reversed(refined):
            f=(x/rx)**2+((y-cy)/ry)**2-1
            if f<=0:
                if near:
                    nz,nf=near; z+=(nz-z)*(-f)/(nf-f)
                return head.z+size*(z+brow(x,y,z))
            near=(z,f)
        return head.z
    for s in (-1,1):
        ear(b,p(s*.327,.361,-.073),s,.13*size,.136*size,fur)
        # Set the socket on the front-lateral plane of the skull; project the
        # eyebrow outwards so both eye and orbital arch read in profile.
        eye(b,p(s*.247,.119,.385),s,.103*size,.046*size,.62,fur,True,surface)
        # Cheek whisker pads are tapered forward, not hemispheres facing camera.
        b.tube([p(s*x,y,z) for x,y,z in ((.154,-.119,.31),(.158,-.135,.41),(.135,-.155,.54),(.117,-.157,.65),(.092,-.147,.70))],
               [(size*x,size*y) for x,y in ((.118,.091),(.145,.125),(.144,.127),(.125,.105),(.067,.055))],
               lambda j,a:mix(0xe7c99b,0xffe8bd,.45*max(0,-math.sin(a))),16,"skull")
        sweep(b,[p(s*x,y,z) for x,y,z in ((.087,-.20,.695),(.161,-.235,.624),(.216,-.239,.539),(.258,-.196,.443))],
              [(v*size,v*size*.7) for v in (.006,.015,.017,.006)],0x543c29,"skull",7)
        for x,y,z in ((.221,-.133,.645),(.236,-.164,.621),(.259,-.145,.577),(.238,-.191,.59)):
            lobe(b,p(s*x,y,z),(.013,.009,.013),0x876643,"skull",6)
    b.tube([p(0,y,z) for y,z in ((-.205,.24),(-.252,.36),(-.265,.51),(-.257,.628),(-.235,.675))],
           [(size*x,size*y) for x,y in ((.16,.085),(.216,.099),(.198,.102),(.147,.085),(.078,.055))],
           0xeacda8,16,"jaw")
    b.tube([p(0,-.209,.38),p(0,-.212,.59),p(0,-.20,.667)],
           [(size*x,size*y) for x,y in ((.195,.024),(.17,.034),(.087,.018))],0x593829,12,"jaw")
    # A heart-shaped opaque nose leather, central philtrum and paired nares.
    shape=[(-.147,.033),(-.113,.069),(0,.055),(.113,.069),(.147,.033),(.116,-.02),(.042,-.072),(0,-.085),(-.042,-.072),(-.116,-.02)]
    rings=[]
    for z,k,col in ((.582,.78,0x674637),(.649,1.,0x725044),(.690,.94,0x4b3530)):
        rings.append([b.vertex(p(x*k,-.036+y*k,z-.18*abs(x)),col,"skull") for x,y in shape])
    for u,v in zip(rings,rings[1:]):
        for i in range(len(u)): b.face(u[i],u[(i+1)%len(u)],v[(i+1)%len(u)],v[i])
    center=b.vertex(p(0,-.042,.713),0x61433a,"skull")
    for i in range(len(shape)): b.face(rings[-1][i],rings[-1][(i+1)%len(shape)],center)
    for s in (-1,1):
        lobe(b,p(s*.09,-.028,.691),(.032*size,.012*size,.012*size),0x312623,"skull",8)
        taper(b,[p(s*.154,-.205,.57),p(s*.151,-.263,.573),p(s*.145,-.302,.566)],
              [.030*size,.019*size,.002],0xf2dfb2,"skull")
    taper(b,[p(0,-.110,.700),p(0,-.157,.704),p(0,-.195,.688)],[.009,.011,.007],0x654535,"skull",6)

def mane(b):
    # A flowing, ridged mantle growing from the cheeks and crown onto the
    # shoulder blades. The surface and its scalloped hem are one continuous mesh.
    rings=[]
    levels=[(.0,.30,.34),(.08,.392,.427),(.19,.495,.525),(.32,.571,.616),
            (.47,.598,.64),(.63,.581,.61),(.77,.532,.53),(.89,.461,.43),
            (.97,.395,.341),(1.,.338,.272)]
    for j,(t,rx,ry) in enumerate(levels):
        band=[]
        for i in range(96):
            a=TAU*i/96
            c,s=math.cos(a),math.sin(a)
            side=abs(c); low=max(0,-s); top=max(0,s)
            flutes=13*a+3.9*t*math.cos(a)+.76*math.sin(3*a+.4)+.60*math.sin(7*a+1.25*t)
            ridge=.5+.5*math.cos(flutes)
            ruff=math.sin(math.pi*t)**.65
            relief=(ridge**1.6-.4)*ruff*(.035+.029*side)
            # The crest trails back; below the jaw the long chest bib drops
            # almost vertically. The upper forehead and the ears remain clear.
            front=1.27-.25*top+.07*low-.12*side
            end=-.43-.05*top+1.27*low**1.75+.12*side
            z=front+(end-front)*t-.104*ridge*t*t+.042*math.sin(3*a)
            y=1.85-.32*t-.45*low**2.4*math.sin(math.pi*t*.78)+s*(ry+relief)
            x=c*(rx+relief)
            light=min(1,max(0,.36+.47*s+.17*(1-t)+.13*(ridge-.45)))
            col=mix(0x69402b,0xc59051,light)
            col=mix(col,0xe2af69,.17*max(0,s)*ridge)
            wt=("skull","neck",1-t/.45) if t<.45 else ("neck","ribs",1-(t-.45)/.55)
            band.append(b.vertex((x,y,z),col,*wt))
        rings.append(band)
    for p,q in zip(rings,rings[1:]):
        for i in range(96): b.face(p[i],p[(i+1)%96],q[(i+1)%96],q[i])
    b.face(*reversed(rings[0])); b.face(*rings[-1])
    # Small groups of cheek furnishings run down the face, not around the
    # ruff in uniform concentric layers.
    for row,count in ((0,20),):
        for i in range(count):
            a=TAU*(i+.38*(row%2))/count
            c,s=math.cos(a),math.sin(a)
            if s>.56 or s<-.94: continue
            z=1.31-.13*max(0,s)+.022*math.cos(3*a)
            x=.351*c; y=1.88+.38*s
            side=abs(c); top=max(s,0); lower=max(-s,0)
            length=.15+.075*math.sin(3*a+.9)**2
            start=V((x,y,z))
            d=V((c*(.13+.048*side),-.14-.24*side-.11*lower,-length))
            tip=start+d+V((-.06*c,-.09*side,-.04))
            tangent=V((-s,c,0))
            normal=V((c,s,0))
            w=.088
            curl=math.sin(a*3+row)*.045
            color=mix(0x977046,0xd7aa6b,max(.08,min(.91,.56+.34*s+.08*math.cos(5*a))))
            bands=[]
            for t,r,bulge in ((0,.51,-.016),(.24,1.,.048),(.56,.87,.09),(.80,.47,.060),(1,.028,0)):
                center=start.lerp(tip,t)+normal*(bulge+.05*math.sin(math.pi*t))+tangent*curl*t*t
                ring=[]
                for k in range(8):
                    aa=TAU*k/8
                    q=center+tangent*(w*r*math.cos(aa))+normal*((.027+.025*side)*r*math.sin(aa))
                    tint=mix(color,0xf3c27d,.18*max(0,math.sin(aa))*(1-t))
                    tint=mix(tint,0x503421,.20*t+.08*max(0,-math.cos(aa)))
                    wt=("skull","neck",.64) if row==0 else ("neck","ribs",.65 if row==1 else .24)
                    ring.append(b.vertex(q,tint,*wt))
                bands.append(ring)
            for u,v in zip(bands,bands[1:]):
                for k in range(8): b.face(u[k],u[(k+1)%8],v[(k+1)%8],v[k])
            b.face(*reversed(bands[0])); b.face(*bands[-1])

def wildlife_face(b,name):
    sh,cr,fr,rr,w,d,hd,fur,belly,stance,fam=SPEC[name]
    hd=V(hd)
    dims={"hound":(.286,.28,.69,-.06),"antelope":(.168,.20,.49,-.14),"equid":(.236,.27,.68,-.38),
          "giraffid":(.257,.26,.73,-.16),"bovid":(.365,.30,.61,-.22),"suid":(.280,.24,.67,-.27),"elephant":(.59,.65,.69,-.12)}
    breadth,deep,long,tilt=dims[fam]
    def p(x,y,z): return hd+V((x,y,z))
    sections=[(-.45,.53,.66),(-.2,.91,.96),(.10,1,1),(.35,.89,.86),(.56,.69,.67),(.8,.58,.58),(1.,.58,.47)]
    centers=[p(0,tilt*t,long*t) for t,_,_ in sections]
    if fam!="elephant":
        b.tube(centers,[(breadth*q,deep*r) for _,q,r in sections],
               lambda j,a:mix(fur,0x5a4938,.27*max(0,j-3)/3),14,"skull")
    else:
        path=[(0,.01,-.44),(0,.10,-.26),(0,.10,.00),(0,.027,.22),(0,-.10,.42),(0,-.31,.61),(0,-.55,.71),(0,-.82,.76),
              (.015,-1.13,.75),(.05,-1.42,.65),(.095,-1.61,.49),(.145,-1.72,.33),(.185,-1.69,.17)]
        dims=[(.32,.37),(.51,.55),(.60,.65),(.58,.60),(.48,.46),(.32,.34),(.236,.24),(.196,.21),(.161,.17),(.13,.14),(.104,.11),(.078,.084),(.057,.062)]
        sweep(b,[p(*q) for q in path],dims,fur,["skull"]*5+[("skull","jaw",.66),("jaw","skull",.81)]+["jaw"]*6,18)
    for s in (-1,1):
        isele=fam=="elephant"
        if isele:
            outline=[(.39,.42,-.07),(.56,.54,-.17),(.85,.54,-.31),(1.06,.42,-.49),(1.12,.19,-.61),
                     (1.08,-.05,-.69),(.99,-.28,-.67),(.89,-.39,-.62),(.80,-.59,-.58),
                     (.69,-.71,-.47),(.58,-.67,-.34),(.50,-.43,-.18),(.44,-.18,-.06),(.39,.12,.00)]
            center=V((s*.59,0,-.04)); rows=[]
            for r,offset in ((.12,-.085),(.62,-.085),(1.,0),(.62,.055),(.12,.030)):
                row=[]
                for k,(x,y,z) in enumerate(outline):
                    q=center.lerp(V((s*x,y,z)),r)
                    q.z+=offset+.035*math.sin(2.6*k)*r
                    row.append(b.vertex(hd+q,mix(fur,0x826b62,.27*(1-r)),"skull"))
                rows.append(row)
            for a,c in zip(rows,rows[1:]):
                for i in range(len(c)): b.face(a[i],a[(i+1)%len(c)],c[(i+1)%len(c)],c[i])
            b.face(*reversed(rows[0])); b.face(*rows[-1])
        else:
            ear(b,p(s*breadth*.86,deep*.91,-long*.12),s,breadth*(.52 if fam!="suid" else .60),deep*(.63 if fam=="bovid" else .86),fur,pointed=fam!="hound")
        eye(b,p(s*breadth*.895,deep*.33+tilt*.33,long*.31),s,.095 if isele else max(.047,breadth*.24),
            .043 if isele else max(.024,breadth*.12),2.15,fur)
    if fam!="elephant":
        nose=0xb18c78 if fam=="suid" else 0x514d42 if fam in ("bovid","equid") else 0x6b5841
        b.tube([p(0,tilt,long*.86),p(0,tilt,long),p(0,tilt+.011,long*1.045)],
               [(breadth*u,deep*v) for u,v in ((.54,.48),(.61,.48),(.52,.39))],nose,12,"skull")
        for s in (-1,1):
            lobe(b,p(s*breadth*.31,tilt+.035,long*1.042),(.029,.022,.016),0x382f26,"skull",7)
        b.tube([p(0,-deep*.51,-.025),p(0,tilt*.52-deep*.47,long*.56),p(0,tilt-deep*.32,long*.96)],
               [(breadth*u,deep*v) for u,v in ((.52,.5),(.67,.32),(.49,.20))],mix(fur,belly,.37),10,"jaw")
    def horns(side,points,rs,col):
        taper(b,[p(side*x,y,z) for x,y,z in points],rs,col,"skull",10)
    for s in (-1,1):
        if fam=="antelope":
            horns(s,[(.10,.14,-.04),(.15,.32,-.12),(.20,.53,-.24),(.21,.69,-.27),(.18,.79,-.23),(.16,.86,-.15)],
                  [.059,.063,.048,.034,.021,.004],0x4c4536)
        elif fam=="bovid":
            horns(s,[(.02,.22,-.03),(.23,.26,-.06),(.46,.13,-.07),(.65,.072,-.02),(.76,.15,.08),(.79,.33,.14),(.75,.46,.12)],
                  [(.13,.094),(.16,.13),.116,.083,.057,.032,.005],0xaa9470)
        elif fam=="giraffid":
            horns(s,[(.14,.17,-.07),(.16,.35,-.11),(.17,.51,-.13)],[.075,.052,.048],0x98754c)
            lobe(b,p(s*.17,.51,-.13),(.068,.064,.060),0x71583e,"skull")
        elif fam=="suid":
            horns(s,[(.16,-.21,.38),(.225,-.17,.46),(.30,-.07,.49),(.32,.035,.47)],[.063,.055,.034,.005],0xe8d6ab)
            lobe(b,p(s*.266,-.064,.18),(.067,.062,.096),0x8d705b,"skull")
        elif fam=="elephant":
            horns(s,[(.32,-.23,.38),(.37,-.52,.57),(.39,-.74,.83),(.405,-.78,1.05),(.412,-.72,1.23)],
                  [.124,.104,.076,.039,.006],0xebdab2)
    if fam in ("equid","hound","suid","giraffid"):
        base=V((0,sh+.21*d,fr-.34)); dest=hd+V((0,deep*.76,-long*.20))
        if fam in ("hound","suid"): base=V((0,cr+.36*d,rr+.14))
        rise=.19 if fam=="equid" else .083
        for i in range(10):
            t=i/10; a=base.lerp(dest,t); c=base.lerp(dest,(i+1.5)/10)
            taper(b,[a,a.lerp(c,.48)+V((0,rise,-.055)),c+V((0,rise*.8,-.079))],
                  [(.060,.055),(.048,.063),(.014,.018)],mix(fur,0x382e26,.76),"neck" if t>.32 else "ribs",7)

def muscle_skin(b,budget):
    """Sculpt a continuous skin across the shoulders, hips, toes and belly."""
    points,colors,weights=b.vertices,b.colors,b.weights
    tree=KDTree(len(points))
    for i,p in enumerate(points): tree.insert(p,i)
    tree.balance()
    mesh=bpy.data.meshes.new("Muscle volumes")
    mesh.from_pydata(points,[],b.faces); mesh.update()
    obj=bpy.data.objects.new("Skin sculpture",mesh)
    bpy.context.collection.objects.link(obj)
    bpy.context.view_layer.objects.active=obj
    obj.select_set(True)
    remesh=obj.modifiers.new("Unite muscle volumes","REMESH")
    remesh.mode="VOXEL"; remesh.voxel_size=.020; remesh.use_smooth_shade=True
    bpy.ops.object.modifier_apply(modifier=remesh.name)
    polish=obj.modifiers.new("Soften insertions","SMOOTH")
    polish.factor=.60; polish.iterations=3
    bpy.ops.object.modifier_apply(modifier=polish.name)
    obj.data.calc_loop_triangles()
    simplify=obj.modifiers.new("Sculpt topology","DECIMATE")
    simplify.ratio=min(1,budget/len(obj.data.loop_triangles))
    bpy.ops.object.modifier_apply(modifier=simplify.name)
    b.vertices=[]; b.colors=[]; b.weights=[]
    for v in obj.data.vertices:
        b.vertices.append(tuple(v.co))
        near=tree.find_n(v.co,6)
        factors=[1/(.008+d)**3 for _,_,d in near]
        colorsum=[0,0,0,0]; groups={}
        for (_,i,_),factor in zip(near,factors):
            w=factor/sum(factors)
            for k in range(4): colorsum[k]+=colors[i][k]*w
            for g,weight in weights[i]: groups[g]=groups.get(g,0)+w*weight
        best=sorted(groups.items(),key=lambda x:-x[1])[:2]
        total=sum(w for _,w in best)
        b.weights.append([(g,w/total) for g,w in best]); b.colors.append(tuple(colorsum))
    b.faces=[tuple(p.vertices) for p in obj.data.polygons]
    bpy.data.objects.remove(obj,do_unlink=True)

def build(name,Builder,bones,animate,gaits):
    rig,legs,tail=skeleton(name)
    b=Builder()
    barrel(b,name,legs,tail)
    face_start=None
    if SPEC[name][-1]=="cat":
        muscle_skin(b,2800 if name=="lion" else 1700)
        face_start=len(b.faces)
        cat_face(b,name)
    else:
        muscle_skin(b,1900 if name in ("elephant","giraffe") else 1250)
        wildlife_face(b,name)
    mane_start=len(b.faces)
    if name=="lion": mane(b)
    obj=b.object(name,rig)
    if name=="lion": obj["mane_first_face"]=mane_start
    if face_start is not None:
        obj["face_range"]=[face_start,mane_start]
        obj["skull_end"]=b.skull_end
        obj["skull_first_vertex"]=b.skull_first_vertex
        obj["face_center"]=list(SPEC[name][6])
        obj["face_scale"]=1.17 if name=="cub" else .94 if name=="lioness" else 1.
    obj["coat"]=SPEC[name][-1]=="cat"
    obj["lod_ratios"]=[1.,.46,.22] if name=="lion" else [1.,.62,.34]
    animate(name,rig,legs,SPEC[name],gaits[name])
    if name!="cub":
        sh,_,fr,rr,w,_,head,*_=SPEC[name]
        bones(name,sh,(fr-rr)*.66,w,head,[(j[0],j[1],j[3],p[0],p[1],p[3],f,s) for f,s,p,t,j in legs])
