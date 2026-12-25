"""Palisade / What Cover? Frame-accurate editorial and effects pass."""
from pathlib import Path
import concurrent.futures as cf, math, sys, subprocess as sp
import cv2 as cv
import numpy as np
from PIL import Image, ImageDraw, ImageFont
cv.setNumThreads(1)
sq='square' in sys.argv
W,H=(1080,1080) if sq else (1920,1080)
S=W/1920
# Out time, scene, source frame interval, framing start/end, horizontal anchor
cuts=[
(.8,'sand',6,35,1.05,1.24,.515), (1.6,'duel',77,128,1.31,1.04,.47),
(2.4,'slide',23,84,1.2,1.04,.51), (3.2,'close',16,70,1.14,1.58,.525),
(4.,'street',6,55,1.1,1.24,.48),(4.8,'street',87,149,1.29,1.05,.465),
(5.6,'TAKE',0,0,1,1,.5),(6.8,'breach',3,86,1.23,1.03,.46),
(7.6,'WHAT',0,0,1,1,.5),(8.,'breach',94,143,1.06,1.22,.47),
(8.8,'breach',148,228,1.52,1.12,.47),(9.6,'boost',13,103,1.31,1.03,.51),
(10.4,'rift',8,76,1.03,1.26,.48),(11.2,'dive',9,121,1.4,1.04,.51),
(12.8,'heat',0,110,1.06,1.27,.5),(14.8,'hold',8,107,1.17,1.96,.542),
(16.4,'sniper',0,69,1.05,1.53,.5),(17.6,'sniper',70,124,1.78,1.13,.5),
(18.4,'cross',3,79,1.05,1.15,.495),(19.,'spin',20,76,1.05,1.2,.49),
(19.6,'spin',90,149,1.32,1.09,.445),(20.,'sand',86,110,1.17,1.06,.55),
(20.8,'squad',8,73,1.25,1.04,.48),(21.6,'rocket',0,43,1.04,1.25,.47),
(22.65,'det',24,103,1.44,1.04,.5),(25.2,'PALISADE',0,0,1,1,.5)]
N=round(cuts[-1][0]*60)
hits=[.2,.91,2.63,3.35,4.2,4.8,5.96,6.35,6.8,8.16,8.81,9.92,11.32,11.69,12.14,16.42,17.6,18.52,19.15,19.68,20.19,20.36,21.14,21.74,22.65]
big=[.2,.91,4.8,6.35,9.92,16.42,19.68,20.36,21.74,22.65]
pi=math.pi
def clamp(x):return max(0,min(1,x))
def local(t,a,b):return clamp((t-a)/(b-a))
def ease(x):return x*x*(3-2*x)
def glyph(word,size,width,height,slant=.18):
    font=ImageFont.truetype('/System/Library/Fonts/Supplemental/Impact.ttf',size)
    x,y,r,b=font.getbbox(word)
    im=Image.new('L',(r-x,b-y)); ImageDraw.Draw(im).text((-x,-y),word,font=font,fill=255)
    a=cv.resize(np.array(im),(width-int(height*slant),height),interpolation=cv.INTER_AREA)
    return cv.warpAffine(a,np.float32([[1,-slant,height*slant],[0,1,0]]),(width,height))
def center(mask,y,x=0):
    a=np.zeros((H,W),np.uint8)
    h,w=mask.shape; u=(W-w)//2+x
    a[y:y+h,u:u+w]=mask
    return a
Y,X=np.mgrid[:H,:W].astype('float32')
rad=((X/W-.5)**2+(Y/H-.5)**2)
vignette=np.uint8(np.clip(275-155*rad,0,255))
vignette=cv.merge([vignette]*3)
dots=(np.cos((X+Y)*.41)+np.cos((X-Y)*.41))>1.15
rng=np.random.default_rng(83)
def poster(word):
    logo=word=='PALISADE'
    source,fr=('det',39) if logo else (('breach',18) if word=='TAKE' else ('squad',38))
    p=cv.imread(f'frames/{source}_{fr:04d}.png',0)
    p=cv.resize(p[:,(1920-W)//2:(1920+W)//2],(W,H))
    base=np.empty((H,W,3),np.uint8)
    if word=='WHAT':
        base[:]=(34,62,241);base[p>153]=(33,94,255);base[p<74]=(25,32,205)
    else:
        base[:]=(39,21,9);base[p>150]=(56,31,12);base[p<75]=(27,14,5)
        if logo:base=cv.GaussianBlur(base,(21,21),5)
    base[dots]=base[dots]*.71
    for j in range(78):
        a=rng.uniform(0,2*pi); l=rng.uniform(.38,.62)
        def pt(r,o):return (int(W*(.5+r*math.cos(a+o))),int(H*(.5+r*math.sin(a+o))))
        cv.fillConvexPoly(base,np.int32([pt(l,0),pt(1,.008),pt(1,-.01)]),(27,43,219) if word=='WHAT' else (67,39,17))
    if logo:
        mask=center(glyph(word,540,int(W*.83),int(W*.175)),int(H*.49-W*.0875))
        h=int(H*.49+W*.0875)+60
        sub=center(glyph('M A C    /    B E T A',130,int(W*.28),int(W*.026),0),h)
        base[sub>105]=(67,195,255)
        for side in (-1,1):
            x=int(W*(.5+side*.223))
            cv.line(base,(x-int(W*.08),h+int(W*.011)),(x+int(W*.08),h+int(W*.011)),(49,107,244),3)
    else:
        mask=center(glyph(word,420,int(W*(.60 if sq else .51)),258),236,int(W*.016))
        mask|=center(glyph('COVER'+('?' if word=='WHAT' else '.'),450,int(W*(.84 if sq else .72)),307),513,-int(W*.02))
    for k in range(21,0,-3):
        shade=np.roll(mask,(k,-k//4),(0,1))>115
        base[shade]=(21,9,3) if k>9 else (24,97,246) if word!='WHAT' else (45,19,8)
    base[mask>96]=(231,249,255)
    base[(mask>96)&(Y>540)]=(194,227,255) if logo else (35,195,255) if word=='TAKE' else (42,23,8)
    if logo:
        m=mask>96
        base[m]=np.column_stack([np.interp(Y[m],[520,740],[246,152]),np.interp(Y[m],[520,740],[252,217]),np.full(m.sum(),255)])
    for j in range(160):
        x,y=rng.integers([0,0],[W,H]); l=int(rng.exponential(17))
        if mask[y,x]>90 and j%5:continue
        cv.line(base,(x,y),(x+l,y-int(l*.15)),(40,105,255) if j%3==0 else (56,33,11),1,cv.LINE_AA)
    return base
cards={n:poster(n) for n in ('TAKE','WHAT','PALISADE')}
grade=np.uint8(np.stack([np.interp(np.arange(256),[0,42,126,211,255],k) for k in ([21,51,136,217,249],[10,36,131,217,254],[3,25,133,235,255])],1)[None,:,:])
def sparks(im,x,y,t,seed,blue=False):
    rnd=np.random.default_rng(seed)
    # Project divergent particles at varying depths. Faster, closer fragments leave longer streaks.
    for a,s,z,r in rnd.uniform([0,350,-.72,0],[6.283,2500,.7,1],size=(95,4)):
        def at(u):
            u=max(0,u)
            f=u/(1+z*u*2.1)
            return int(x+math.cos(a)*s*f),int(y+(math.sin(a)*s-430+1600*u)*f)
        if t>.14+.33*r:continue
        cv.line(im,at(t),at(t-.014),((255,248,107) if blue else (65,180,255)) if r>.35 else (224,246,255),1+int(r*2),cv.LINE_AA)
def frame(i):
    t=i/60; j=next(j for j,a in enumerate(cuts) if t<a[0]); end,n,st,en,z1,z2,anchor=cuts[j]
    start=cuts[j-1][0] if j else 0; dt=t-start; u=dt/(end-start)
    card=n in cards
    age=t-max([h for h in hits if h<=t] or [-1])
    bang=t-max([h for h in big if h<=t] or [-1])
    shake=math.exp(-age*14)
    if card:
        im=cards[n]; z=1.01+.33*math.exp(-dt*33)+.045*u
        x=W/2;y=H/2
    else:
        # Retime the two shots that hang in the air, with a brief hold on impact.
        k=u
        if n=='sand' and j==0:k=np.interp(u,[0,.25,.64,1],[0,.31,.42,1])
        if n=='sniper' and st==70:k=u**1.6
        if n=='breach' and st==61:k=1-(1-u)**1.65
        f=round(st+(en-st)*k)
        im=cv.imread(f'frames/{n}_{f:04d}.png')
        if im is None:raise FileNotFoundError((n,f))
        z=z1+(z2-z1)*u+.065*shake
        x=1920*anchor;y=540
        if n=='hold':y-=95*u
        if n=='cross' and sq:x=805+310*u
        if n=='sand' and sq:z=1.014; x=983
        if n=='det':y-=75*(1-u)
        if n=='spin' and sq:x=845
        x=np.clip(x,W/(2*z),1920-W/(2*z))
        y=np.clip(y,H/(2*z),1080-H/(2*z))
    tilt=shake*math.sin(132*t)*1.28+(0 if card or n in ('sniper','heat') else (u-.5)*2.25*(-1)**j)
    M=cv.getRotationMatrix2D((float(x),float(y)),tilt,z)
    M[:,2]+=(W*.5-x+shake*math.cos(181*t)*21,H*.5-y+shake*math.sin(99*t)*17)
    if sq and n=="sand":
        M[0]*=.808; M[0,2]+=W*.096
    im=cv.warpAffine(im,M,(W,H),borderMode=cv.BORDER_REFLECT_101)
    if not card:
        im=cv.LUT(im,grade)
        if n=='sniper':
            # Fine range markings stay on the lens as the camera pushes in.
            center=(W//2,H//2);a,b=center
            for r in [465,471]:
                cv.circle(im,center,r,(39,31,19),3,cv.LINE_AA)
            for q in (-1,1):
                cv.line(im,(a+q*53,b),(a+q*466,b),(33,25,13),3)
                cv.line(im,(a,b+q*56),(a,b+q*466),(33,25,13),3)
                for p in range(1,10):
                    yy=b+q*44*p
                    cv.line(im,(a-11,yy),(a+11,yy),(33,25,13),2)
            cv.circle(im,center,5,(21,50,255),-1)
            im=cv.multiply(im,cv.merge([np.uint8(np.clip(270-((X-a)**2+(Y-b)**2-201000)*.0025,24,255))]*3),scale=1/255)
        if n=="dive":
            im=cv.addWeighted(im,1.18,cv.GaussianBlur(im,(9,9),3),-.18,0)
        if n in ('boost','rift','dive') or bang<.21:
            rnd=np.random.default_rng(i//3)
            for a,s,l in rnd.uniform([0,.38,.05],[2*pi,.73,.26],size=(52,3)):
                def at(r):return int(W*(.5+math.cos(a)*r)),int(H*(.5+math.sin(a)*r))
                cv.line(im,at(s),at(s+l), (235,243,249),1,cv.LINE_AA)
        if 0<=bang<.46 and n in ('sand','duel','breach','sniper','squad','det'):
            sparks(im,W*(.76 if n=='sand' and sq else .675 if n=='sand' else .5),H*(.37 if n=='det' else .45),bang,int(100*(t-bang)+.5),t<1.5)
        # Bright-pass bloom with horizontal flare on the hottest speculars.
        down=cv.resize(im,(W//6,H//6))
        glow=cv.subtract(down,(194,194,194,0))
        glow=cv.addWeighted(cv.GaussianBlur(glow,(0,0),3),0.86,cv.GaussianBlur(glow,(0,0),15, sigmaY=1),.55,0)
        im=cv.add(im,cv.resize(glow,(W,H)))
        im=cv.multiply(im,vignette,scale=1/255)
    elif n=='PALISADE':
        sparks(im,.51*W,.58*H,dt,38)
        if dt>.54:
            # Glint travelling along the lettering
            mask=cv.inRange(im,(118,158,193),(255,255,255))
            line=np.uint8(np.clip(92-abs(X-Y*(-.19)-W*(dt-.51)),0,92))
            im=cv.add(im,cv.merge([line]*3),dst=im,mask=mask)
    if age<.095:
        b,g,r=cv.split(im);shift=int(12*shake)
        im=cv.merge([np.roll(b,-shift,axis=1),g,np.roll(r,shift,axis=1)])
    if bang<.075 and not card:
        im=cv.convertScaleAbs(im,alpha=1+.085*shake,beta=21*shake)
    if t>24.92:im=cv.convertScaleAbs(im,alpha=clamp((25.2-t)/.28))
    return im
if 'preview' in sys.argv:
    samples=[.25,1.,1.98,2.8,3.44,4.49,5.15,6.05,6.85,7.47,8.4,9.1,9.78,10.9,11.9,14.56,15.5,16.6,18.05,18.75,19.8,20.4,21.2,21.9,23.45]
    ims=[cv.resize(frame(round(t*60)),(240 if sq else 340,240 if sq else 191)) for t in samples]
    cv.imwrite('check'+str(W)+'.jpg',np.vstack([np.hstack(ims[i:i+5])for i in range(0,len(ims),5)]))
else:
    p=sp.Popen(f'ffmpeg -y -v error -f rawvideo -pix_fmt bgr24 -s {W}x{H} -r 60 -i - -an -c:v libx264 -preset veryfast -crf 15 -pix_fmt yuv420p -threads 5 -movflags +faststart film{W}.mp4'.split(),stdin=sp.PIPE)
    with cf.ThreadPoolExecutor(4) as pool:
        for i in range(0,N,24):
            for a in pool.map(frame,range(i,min(N,i+24))):p.stdin.write(a.data)
            if i%120==0:print(i,flush=True)
    p.stdin.close();sys.exit(p.wait())
