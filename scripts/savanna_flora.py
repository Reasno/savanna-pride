"""Savanna vegetation shaped by the open reference silhouettes."""
import math
from mathutils import Vector
from quadrupeds import mix, sweep

TAU=math.tau

def crown(b,center,radii,phase,dark,light):
    # Irregular elliptical canopy, within the camera collision envelope.
    cx,cy,cz=center
    rx,ry,rz=radii
    rings=[]
    for h,span in ((-.79,.48),(-.46,.84),(.05,.96),(.50,.80),(.92,.41)):
        row=[]
        for i in range(9):
            a=TAU*i/9
            rough=.89+.067*math.sin(3*a+phase)+.039*math.cos(5*a-phase)
            taper=min(span*rough,math.sqrt(1-h*h)*.97)
            x,z=math.cos(a)*taper,math.sin(a)*taper
            c=mix(dark,light,.42+.39*h+.12*math.cos(3*a+phase))
            row.append(b.vertex((cx+rx*x,cy+ry*h,cz+rz*z),c))
        rings.append(row)
    for a,c in zip(rings,rings[1:]):
        for i in range(9):
            k=(i+1)%9
            b.face(a[i],a[k],c[k],c[i])
    b.face(*reversed(rings[0]))
    b.face(*rings[-1])

def acacia(Builder,world):
    b=Builder()
    trunk=[(0,-.22,0),(.025,.25,.015),(.103,1.04,-.07),(.181,1.85,-.03),(.27,2.62,.065)]
    sweep(b,trunk,[(r,r*.87) for r in (.275,.245,.193,.157,.137)],
          lambda j,a,q:mix(0x5b4834,0xa18a58,.46+.21*math.cos(a*3.+.19*j)), "root",8)
    for i,branch in enumerate(world["acacia"]):
        tip=Vector(branch["end"])
        fork=Vector(trunk[2 if i==1 else 3])
        mid=fork.lerp(tip,.42)+Vector((.10*(-1 if i%2 else 1),-.20,.06))
        knee=mid.lerp(tip,.51)+Vector((0,.08,-.11 if i%2 else .12))
        sweep(b,[fork,mid,knee,tip],[(r,r*.88) for r in (.145,.112,.083,.038)],
              lambda j,a,q:mix(0x5e4d34,0xa38c5a,.48+.19*math.cos(a*3.)), "root",6)
        fork2=mid.lerp(knee,.52)
        edge=tip+Vector((.36*math.copysign(1,tip.x),-.03,-.23 if i%2 else .25))
        b.beam(fork2,edge,.053,.017,0x88734a,sides=5)
        for j,(c,r) in enumerate(branch["leaves"]):
            # The first tier is a broad, shaded skirt. The higher tier is
            # smaller and broken up by the gaps between branching crowns.
            crown(b,c,r,i*.92+j*.57,0x465638 if not j else 0x5d7040,
                  0xa8aa68 if not j else 0xb6b878)
    b.object("acacia")

def thicket(Builder):
    b=Builder()
    for i,(center,scale) in enumerate((((-.40,.40,.06),(.52,.34,.46)),
                                       ((.34,.45,-.15),(.54,.40,.47)),
                                       ((.03,.62,.32),(.55,.36,.44)))):
        b.beam((center[0]*.13,-.052,center[2]*.2),(center[0],center[1],center[2]),.086,.043,0x80764c,sides=5)
        b.oval(center,scale,0x76814c+i*0x070703,rings=3,sides=8)
    b.object("bush")

def blade(b,angle,rise,bend,wide,x,z):
    d=(math.cos(angle),math.sin(angle))
    cross=(-d[1],d[0])
    points=[
        (x+cross[0]*wide,-.035,z+cross[1]*wide),
        (x-cross[0]*wide,-.035,z-cross[1]*wide),
        (x+d[0]*bend*.38-cross[0]*wide*.50,rise*.61,z+d[1]*bend*.38-cross[1]*wide*.50),
        (x+d[0]*bend*.38+cross[0]*wide*.50,rise*.61,z+d[1]*bend*.38+cross[1]*wide*.50),
        (x+d[0]*bend,rise,z+d[1]*bend),
    ]
    ids=[b.vertex(p,(0x857a47,0x857a47,0xc0ae69,0xb39f57,0xe8d095)[k],alpha=(.63,.63,.47,.47,.056)[k])
         for k,p in enumerate(points)]
    b.face(*ids[:4])
    b.face(ids[3],ids[2],ids[4])

def ground_cover(Builder):
    for flower in (False,True):
        b=Builder()
        for i in range(4 if not flower else 3):
            a=i*2.399+.39
            blade(b,a,(.57,.31,.69,.42)[i],(.23,.38,.20,.30)[i],(.075,.061,.055,.066)[i],
                  .068*math.cos(a),.068*math.sin(a))
        if flower:
            for i,(x,y,z) in enumerate(((-.16,.47,.12),(.21,.61,-.04))):
                b.beam((x*.3,-.04,z*.2),(x,y,z),.044,.025,0x989158,sides=4)
                center=b.vertex((x,y+.031,z),0xe6b34e,alpha=.94)
                for j in range(5):
                    a=TAU*j/5+.4*i
                    ids=[b.vertex((x+r*math.cos(a+t),y+h,z+r*math.sin(a+t)),col,alpha=.90)
                         for r,h,t,col in ((.07,.035,-.36,0xf3df95),(.17,.062,0.,0xf8e8b9),(.074,.04,.38,0xf3df95))]
                    b.face(center,ids[2],ids[1],ids[0])
        b.object("flower" if flower else "grass")
