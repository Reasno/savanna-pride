"""Bake stance-constrained limb poses as editable Blender Actions."""
import math
import bpy
from mathutils import Vector, Matrix
from quadrupeds import xyz

V=Vector
TAU=math.tau

def smooth(t):
    t=max(0,min(1,t))
    return t*t*(3-2*t)


def digitigrade_hind_chain(hip, ankle, points, flexion, profile):
    """Solve stifle and hock on opposite sides of the hoof-to-hip line.

    The hock angle sets the effective stifle-to-hoof length. Adjust that
    angle for reach before solving the two triangles, so the hoof tracks
    its target without the hock folding flat or flipping backward.
    """
    a,k,h,f = points
    upper,lower,cannon = (k-a).length,(h-k).length,(f-h).length
    toward = ankle-hip
    distance = toward.length
    axis = toward.normalized()
    rest_hock = (k-h).angle(f-h)
    flexion_degrees, minimum_degrees = profile
    desired = rest_hock-math.radians(flexion_degrees)*flexion
    low = math.radians(minimum_degrees)
    high = math.radians(159)
    reach = max(0.,distance-upper+.002)
    if reach > abs(lower-cannon):
        needed = (lower*lower+cannon*cannon-reach*reach)/(2*lower*cannon)
        low = max(low,math.acos(max(-1.,min(1.,needed))))
    angle = min(high,max(low,desired))
    diagonal = math.sqrt(lower*lower+cannon*cannon-2*lower*cannon*math.cos(angle))
    distance = max(abs(upper-diagonal)+.002,min(upper+diagonal-.002,distance))
    ankle = hip+axis*distance
    along = (upper*upper-diagonal*diagonal+distance*distance)/(2*distance)
    forward = V((0,0,1))
    bend = (forward-axis*forward.dot(axis)).normalized()
    stifle = hip+axis*along+bend*math.sqrt(max(0.,upper*upper-along*along))
    axis = (ankle-stifle).normalized()
    bend = (forward-axis*forward.dot(axis)).normalized()
    along = (lower*lower-cannon*cannon+diagonal*diagonal)/(2*diagonal)
    hock = stifle+axis*along-bend*math.sqrt(max(0.,lower*lower-along*along))
    return stifle,hock,ankle


# Touchdown times are ordered hind left/right, fore left/right. Duty gives
# the fraction of the cycle from impact to toe-off. Elephant remains supported
# throughout fast travel; giraffe walks laterally and gallops asymmetrically.
RUN = {
    "cat": ((0,.105,.55,.442),.32,.24,.125),
    "hound": ((0,.13,.43,.57),.38,.19,.071),
    "antelope": ((0,.055,.451,.505),.245,.36,.167),
    "equid": ((0,.14,.485,.635),.32,.255,.100),
    "giraffid": ((0,.085,.49,.59),.36,.205,.077),
    "bovid": ((0,.15,.50,.65),.405,.152,.063),
    "suid": ((0,.09,.48,.58),.345,.185,.079),
    "elephant": ((0,.50,.18,.68),.57,.081,.025),
}

def clear_elephant_trunk(skull, jaw, jaw_root, samples):
    """Swing the weighted lower trunk forward when the head dips."""
    pivot = jaw @ jaw_root
    points = [(skull @ p, (jaw @ p)-pivot, w) for p,w in samples]

    def lowest(angle):
        sine, cosine = math.sin(angle), math.cos(angle)
        return min(a.z*(1-w) + (pivot.z+b.z*cosine-b.y*sine)*w for a,b,w in points)

    clearance = .045
    if lowest(0.) >= clearance:
        return jaw
    lo, hi = 0., 1.15
    for _ in range(16):
        mid = (lo+hi)*.5
        if lowest(mid) < clearance:
            lo = mid
        else:
            hi = mid
    swing = Matrix.Translation(pivot) @ Matrix.Rotation(-hi,4,"X") @ Matrix.Translation(-pivot)
    return swing @ jaw


def animate(name,rig,legs,spec,gait,only=None,*,drink_fit=None,plant_feet=False,tail_clearance=False,
            hind_profile=None,trunk_samples=()):
    import lion_motion
    sh,cr,fr,rr,_,_,_,_,_,_,fam=spec
    walk,run,_,_=gait
    cat=fam=="cat"
    if name == "gazelle" and hind_profile is None:
        hind_profile=(29,63)
    r_off,r_duty,r_lift,r_bob=RUN[fam]
    walk_lateral=.09 if fam=="giraffid" else .20 if fam=="elephant" else .24
    w_off=(0,.5,walk_lateral,.5+walk_lateral)
    rest={b.name:b.matrix_local.copy() for b in rig.data.bones}
    inv={n:m.inverted() for n,m in rest.items()}
    rig.animation_data_create()
    actions=[("idle",24,True),("walk",32,True),("run",40,True),("stalk",32,True),
             ("bite",21,False),("roar",17,False),("air",25,False),("land",17,False)]
    if name == "lion":
        actions.extend((clip, 25, False) for clip in sorted(lion_motion.CLIPS-{"air", "land"}))
    if name in ("gazelle","zebra","warthog","buffalo","lion","lioness","cub"):
        actions.append(("drink",32,True))
    # Fit the lowered muzzle while the support limbs flex under the chest.
    compression={"gazelle":.35,"zebra":.25,"buffalo":.50,"warthog":.12,
                 "lion":.48,"lioness":.38,"cub":.30}.get(name,0)
    if compression:
        mouth={"gazelle":(-.14,.49),"zebra":(-.38,.68),
               "buffalo":(-.22,.61),"warthog":(-.27,.67),
               "lion":(-.20,.62),"lioness":(-.20,.62),"cub":(-.20,.62)}[name]
        reach=1.35
        if drink_fit:
            mouth,compression,reach=drink_fit
        head=V(spec[6]); shoulder=V((0,sh,fr))
        delta=head-shoulder
        def muzzle(a,b):
            def rotate(y,z,t):
                return y*math.cos(t)-z*math.sin(t),y*math.sin(t)+z*math.cos(t)
            y,z=rotate(delta.y,delta.z,a)
            my,mz=rotate(mouth[0],mouth[1],a+b)
            return sh-compression+y+my,fr+z+mz
        limits = (range(12,104),range(-42,49)) if drink_fit else (range(20,73),range(49))
        choices=((i*.025,j*.025) for i in limits[0] for j in limits[1])
        drink_neck,drink_skull=min(choices,key=lambda ab:
            (muzzle(*ab)[0]-.06)**2*(70 if drink_fit else 12)+(muzzle(*ab)[1]-reach)**2
            +(.10 if drink_fit else .006)*ab[1]**2)
    for action_name,frames,loop in actions:
        if only is not None and action_name not in only: continue
        action=bpy.data.actions.new(rig.name+" / "+action_name)
        action["clip"],action["frames"],action["loop"]=action_name,frames,loop
        action.use_fake_user=True
        rig.animation_data.action=action
        prev={}
        for i in range(frames):
            t=i/(frames if loop else frames-1)
            ph=TAU*t
            skins={}
            def store(n,world):
                skins[n]=world @ inv[n]
            def body(n,tilt=0,side=0,dy=0,dx=0):
                b=rig.data.bones[n]
                parent=skins[b.parent.name] if b.parent else Matrix.Identity(4)
                origin=rest[n].translation
                rot=Matrix.Rotation(tilt,4,"X") @ Matrix.Rotation(side,4,"Z")
                transform=Matrix.Translation(xyz((dx,dy,0))) @ parent @ Matrix.Translation(origin) @ rot @ Matrix.Translation(-origin)
                store(n,transform @ rest[n])
            def aim(n,start,end):
                rb=rig.data.bones[n]
                rot=(rb.tail_local-rb.head_local).normalized().rotation_difference((xyz(end)-xyz(start)).normalized())
                pose=Matrix.Translation(xyz(start)) @ rot.to_matrix().to_4x4() @ rest[n].to_3x3().to_4x4()
                store(n,pose)
            gait_clip=action_name in ("walk","run","stalk")
            fast=action_name=="run"; stalk=action_name=="stalk"
            off=r_off if fast else w_off
            duty=r_duty if fast else .72 if stalk else .635
            stride=run if fast else walk*(.71 if stalk else 1.)
            lift=(r_lift if fast else .105 if not stalk else .065)*sh
            bob=roll=pitch=flex=neck=jaw=lean=0
            lion_action = name == "lion" and action_name in lion_motion.CLIPS
            if gait_clip:
                if fast and fam!="elephant":
                    # The center of mass drops into compression after hind
                    # contact, extending towards fore contact and suspension.
                    bob=sh*r_bob*(-.15-.58*math.sin(2*ph+.15))
                    pitch=(.093 if cat else .052)*math.sin(ph-.6)
                    flex=(.175 if cat else .105 if fam=="hound" else .043)*math.sin(ph+.56)
                else:
                    bob=sh*(.012 if stalk else .021)*math.cos(ph*2+.3)
                    roll=.021*sh*math.sin(ph-.24)
                    flex=.018*math.cos(ph)
                if stalk and cat: bob-=.155*sh
                if fast:
                    bob-=sh*(.117 if cat else .052 if fam=="elephant" else .055 if fam=="hound" else .021)
                elif fam=="elephant":
                    bob-=.019*sh
                neck=-.72*(pitch+flex)+(.018 if fam!="giraffid" else .039)*math.sin(ph)
            elif lion_action:
                bob,pitch,flex,neck,lean=lion_motion.body(action_name,t,sh)
            elif action_name=="air":
                tuck=math.sin(math.pi*t)
                bob=-.125*sh*(1-smooth(t/.20))
                pitch=.14*math.sin(ph); flex=-.17*tuck; neck=-pitch*.68
            elif action_name=="land":
                pulse=math.sin(math.pi*t)**.8*(1-t)
                bob=-.27*sh*pulse; pitch=.135*pulse; flex=.12*pulse; neck=-.17*pulse
            elif action_name=="bite":
                pulse=math.sin(math.pi*t)**1.5
                neck=(.25 if cat or fam=="hound" else .31)*pulse
                pitch=.058*pulse
                jaw=(.51 if cat or fam=="hound" else .11)*math.sin(math.pi*min(1,t/.56))
            elif action_name=="roar":
                neck=-.23*math.sin(math.pi*t); jaw=.57*math.sin(math.pi*t)
            elif action_name=="drink":
                bob=-compression
                neck=drink_neck+.012*math.sin(ph)
                jaw=.025*(.5+.5*math.sin(ph*2))
            elif fam=="giraffid":
                # Keep the four support limbs still while the neck breathes.
                neck=.008*math.sin(ph)
            else: bob=.008*sh*math.sin(ph)
            body("root",dy=bob,dx=roll)
            body("loin",pitch)
            body("ribs",flex)
            if lean:
                # Roll around the lion's forward axis, retaining its facing.
                pivot=skins["loin"] @ rest["loin"].translation
                turn=Matrix.Translation(pivot) @ Matrix.Rotation(lean,4,"Y") @ Matrix.Translation(-pivot)
                for key in ("loin", "ribs"):
                    skins[key]=turn @ skins[key]
            body("neck",neck)
            body("skull",drink_skull+.008*math.sin(ph*2) if action_name=="drink" else -.26*(pitch+flex+neck))
            body("jaw",jaw)
            for j,n in enumerate(("mane_left","mane_right","mane_bib","mane_nape")):
                if n in rest:
                    pulse=math.sin(math.pi*t)*math.sin(TAU*t-.5-j*.2)
                    body(n,.014*pulse, .006*pulse*(-1 if j==0 else 1))
            for j in range(4):
                wave=math.sin(ph-j*.49)
                body(f"tail{j}",(.035*wave if fast else .014*wave) if loop else -.075*math.sin(math.pi*t),(.095 if cat else .046)*wave if loop else .026*j*math.sin(math.pi*t))
            if (plant_feet or name in ("lion","giraffe")) and gait_clip:
                # Meet the support polygon with the pelvis and chest, rather
                # than stretching one of the joints or lifting the planted toe.
                drop=0.
                for fore,side,points,_,_ in legs:
                    u=(t-off[(2 if fore else 0)+(side>0)])%1
                    if u>=duty: continue
                    a,k,h,ank=points
                    loc=skins["ribs" if fore else "loin"] @ xyz(a)
                    hip=V((loc.x,loc.z,-loc.y))
                    end=ank.copy()
                    end.z+=stride*(duty*.5-u)
                    shank=(-.11 if fore else -.24)*(2*u/duty-1)
                    canon=h-ank
                    cs,sn=math.cos(shank),math.sin(shank)
                    target=end+V((canon.x,canon.y*cs-canon.z*sn,canon.y*sn+canon.z*cs))
                    leg=(k-a).length+(h-k).length-.012
                    hreach=(hip.x-target.x)**2+(hip.z-target.z)**2
                    budget=math.sqrt(max(.025,leg*leg-hreach))
                    drop=max(drop,hip.y-target.y-budget)
                for skin in skins.values():
                    skin.translation+=xyz((0,-drop,0))
            if trunk_samples:
                skins["jaw"] = clear_elephant_trunk(skins["skull"],skins["jaw"],
                                                    rest["jaw"].translation,trunk_samples)
            if tail_clearance:
                # The hanging tail follows the pelvis but clears the ground
                # during the deepest chest and hip compression.
                pivot=skins["tail0"] @ rest["tail0"].translation
                tip=skins["tail3"] @ rig.data.bones["tail3"].tail_local
                clearance=.15
                if tip.z<clearance and tip.y>pivot.y:
                    radius=math.hypot(tip.y-pivot.y,tip.z-pivot.z)
                    angle=math.asin(max(-1,min(1,(clearance-pivot.z)/radius)))
                    angle-=math.atan2(tip.z-pivot.z,tip.y-pivot.y)
                    swing=Matrix.Translation(pivot) @ Matrix.Rotation(max(0,angle),4,"X") @ Matrix.Translation(-pivot)
                    for joint in range(4):
                        key=f"tail{joint}"
                        skins[key]=swing @ skins[key]
            for fore,side,points,toe,joints in legs:
                a,k,h,ank=points; upper,lower,cannon,foot=joints
                parent="ribs" if fore else "loin"
                loc=skins[parent] @ xyz(a)
                hip=V((loc.x,loc.z,-loc.y))
                end=ank.copy(); rollfoot=shank=hind_flexion=0
                if gait_clip:
                    idx=(2 if fore else 0)+(side>0)
                    u=(t-off[idx])%1
                    half=stride*duty*.5
                    if u<duty:
                        end.z+=half-stride*u
                        shank=(-.11 if fore else -.24)*(2*u/duty-1)
                    else:
                        s=(u-duty)/(1-duty)
                        # Hermite swing matches the stance velocity at both
                        # boundaries, keeping the world-space toe still at impact.
                        end.z+=-half+2*half*smooth(s)-stride*(1-duty)*s*(1-s)*(1-2*s)
                        pulse=math.sin(math.pi*s)**1.55
                        end.y+=lift*pulse*(1.05 if not fore else 1.)
                        hind_flexion=pulse
                        shank=((.26 if name=="lion" else .35) if fore else -.59)*pulse
                        rollfoot=((.20 if name=="lion" else .32) if fore else .48)*math.sin(TAU*s)*pulse
                elif lion_action:
                    dy,dz,dx,shank,rollfoot=lion_motion.paw(action_name,t,fore,side,sh)
                    end += V((dx,dy,dz))
                    hind_flexion=max(0,dy/sh)
                elif action_name=="air":
                    apex=math.sin(math.pi*t)
                    if fore:
                        end.y+=sh*(.44*apex+.055*t)
                        end.z+=sh*(.23*apex+.23*smooth((t-.55)/.45))
                        shank=.48*apex
                    else:
                        end.y+=sh*(.44*apex**1.6+.14*t)
                        end.z+=sh*(-.37*math.sin(TAU*t)+.12*t)
                        shank=-.71*apex
                        hind_flexion=apex
                    rollfoot=.39*apex
                elif action_name=="land":
                    # Forefeet touch first. The rear pair lands after them
                    # while the shoulders and hips sink and recover.
                    end.z+=sh*(.23 if fore else .12)*(1-smooth(t/.8))
                    end.y+=sh*(.055 if fore else .14)*(1-smooth(t/(.10 if fore else .32)))
                elif action_name=="bite" and fore and fam!="elephant":
                    end.z+=.20*sh*math.sin(math.pi*t)
                    end.y+=.10*sh*math.sin(math.pi*t)**2
                if hind_profile is not None and not fore:
                    knee,hock,end=digitigrade_hind_chain(hip,end,points,hind_flexion,hind_profile)
                    aim(upper,hip,knee); aim(lower,knee,hock); aim(cannon,hock,end)
                    vec=toe-ank; cs,sn=math.cos(rollfoot),math.sin(rollfoot)
                    aim(foot,end,end+V((vec.x,vec.y*cs-vec.z*sn,vec.y*sn+vec.z*cs)))
                    continue
                # Solve the upper limb and lower limb to the carpus/tarsus
                # while holding cannon length fixed. Fore elbows fold caudally;
                # hind stifles fold cranially. Telescoping bones are not used.
                canon=h-ank
                cs,sn=math.cos(shank),math.sin(shank)
                target=end+V((canon.x,canon.y*cs-canon.z*sn,canon.y*sn+canon.z*cs))
                v=target-hip; dist=v.length; direct=v.normalized()
                l1=(k-a).length; l2=(h-k).length
                reach=max(abs(l1-l2)+.0001,min(l1+l2-.0001,dist))
                actual=hip+direct*reach
                end+=actual-target
                along=(l1*l1-l2*l2+reach*reach)/(2*reach)
                pole=V((0,0,-1 if fore else 1))
                perp=(pole-direct*pole.dot(direct)).normalized()
                knee=hip+direct*along+perp*math.sqrt(max(0,l1*l1-along*along))
                aim(upper,hip,knee); aim(lower,knee,actual); aim(cannon,actual,end)
                vec=toe-ank; cs,sn=math.cos(rollfoot),math.sin(rollfoot)
                aim(foot,end,end+V((vec.x,vec.y*cs-vec.z*sn,vec.y*sn+vec.z*cs)))
            for bone in rig.data.bones:
                n=bone.name
                parent=skins[bone.parent.name] if bone.parent else Matrix.Identity(4)
                basis=inv[n] @ parent.inverted() @ skins[n] @ rest[n]
                pb=rig.pose.bones[n]
                pb.rotation_mode="QUATERNION"
                loc,rot,_=basis.decompose()
                if n in prev: rot.make_compatible(prev[n])
                prev[n]=rot.copy()
                pb.location,pb.rotation_quaternion=loc,rot
                pb.keyframe_insert("location",frame=i+1,group=n)
                pb.keyframe_insert("rotation_quaternion",frame=i+1,group=n)
        action["slot"]=rig.animation_data.action_slot.identifier
    rig.animation_data.action=None
    for b in rig.pose.bones: b.matrix_basis=Matrix.Identity(4)

def add_drinking(root, names=("gazelle","zebra","warthog","buffalo","lion","lioness","cub")):
    """Add water actions to existing rigs without replacing meshes or clips."""
    import json
    from quadrupeds import SPEC
    gaits=json.loads((root/"assets/models/gaits.json").read_text())
    def game(v):
        return V((v.x,v.z,-v.y))
    for name in names:
        rig=bpy.data.objects[name+" rig"]
        legs=[]
        for fore in (True,False):
            for side in (-1,1):
                label=("F" if fore else "H")+("L" if side<0 else "R")
                joints=[label+s for s in ("_upper","_lower","_cannon","_foot")]
                points=[game(rig.data.bones[j].head_local) for j in joints]
                toe=game(rig.data.bones[joints[-1]].tail_local)
                legs.append((fore,side,points,toe,joints))
        for action in list(bpy.data.actions):
            if action.name==rig.name+" / drink":
                bpy.data.actions.remove(action,do_unlink=True)
        spec=SPEC[name]
        drink_fit=None
        if "drink_fit" in rig:
            size,reach,compression,forward=rig["drink_fit"]
            drink_fit=((size,reach),compression,forward)
            fore,hind,head=[game(rig.data.bones[j].head_local) for j in ("neck","loin","skull")]
            spec=list(spec)
            spec[:4]=[fore.y,hind.y,fore.z,hind.z]
            spec[6]=head
        animate(name,rig,legs,spec,gaits[name],only={"drink"},drink_fit=drink_fit,
                tail_clearance=bool(rig.get("tail_clearance",False)))
    bpy.context.preferences.filepaths.save_version=0
    bpy.ops.wm.save_as_mainfile(filepath=str(root/"assets/blender/savanna.blend"),check_existing=False)
