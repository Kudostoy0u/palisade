"""Edit the recorded Sound stems and game effects against the locked picture."""
from pathlib import Path
import numpy as np, subprocess as sp
ROOT=Path(__file__).resolve().parent
sr=48000
out=np.zeros((round(25.2*sr),2))
def cue(key,time,db=0,seek=0,length=None,fade=.09,attack=.004,pan=0,speed=1):
    path=ROOT/'sound'/(key+'.wav')
    if path.exists():
        a=np.fromfile(path,'<i2',offset=44).reshape(-1,2)
    else:
        media=ROOT.parents[1]/'crates/pal_audio/media'
        path=next(media.glob(f'b*/{key}.pcm'))
        a=np.repeat(np.fromfile(path,'<i2')[:,None],2,axis=1)
    a=a[round(sr*seek):].astype(float)/32768.
    if speed!=1:
        a=np.column_stack([np.interp(np.arange(0,len(a),speed),np.arange(len(a)),ch) for ch in a.T])
    start=round(time*sr)
    a=a[:min(len(out)-start,round((length or 40)*sr))]
    t=np.arange(len(a))/sr
    gain=np.clip(np.minimum(t/attack,(len(a)/sr-t)/fade),0,1)
    a*=gain[:,None]*10**(db/20)*np.sqrt([1-pan,1+pan])
    out[start:start+len(a)]+=a
cue('rush',0,-3,.333,12.95,.26)
cue('rush',12.69,-2,17.89,4.45,.18,.16)
cue('finale',17.6,-2,0,7.6,.49)
# Clear the music under the wall and just before the sniper trigger.
for a,b,amount in [(4.74,5.48,.46),(6.,6.76,.72),(16.12,17.6,.96)]:
    t=np.arange(len(out))/sr
    out[:]*=1-amount*np.clip(np.minimum((t-a)/.1,(b-t)/.1),0,1)[:,None]
cue('pump',.05,1)
cue('shield',.167,-2,pan=.4)
cue('rip',.517,-5,pan=-.34)
cue('pump',.818,1,speed=.89)
cue('hit',.91,-4)
cue('slide',1.79,-1,pan=.22)
cue('rip',2.09,-7,speed=1.2)
for k,at in enumerate([2.57,2.95,3.21,3.66,4.04,4.43,8.,8.39,11.32,11.84,12.26,17.64,18.,18.42,18.72,19.,19.31]):
    cue('burst',at,3 if k<8 else 1.5,length=.88,pan=(-1)**k*.28,speed=[1,1.19,.93,1.04][k%4])
for at in [3.51,4.31,8.26,11.74,12.18,18.63,19.17]:cue('hit',at,-5,pan=.28)
cue('suck',3.26,-6,length=1.54)
cue('slam',4.77,-2,length=1.21)
cue('rack',5.4,0)
cue('rip',5.67,-1)
cue('boom',6.27,0)
cue('collapse',6.39,-2,pan=-.28)
cue('slam',6.77,-3,speed=1.18)
cue('crash',7.49,-7)
cue('boost',8.68,-2,length=1.1)
cue('buggy',8.71,-1,length=1)
cue('open',9.72,-3,length=1.2)
cue('rip',9.73,-6,pan=.34)
cue('wind',10.24,-3,length=1.09)
cue('select',11.14,-1)
cue('suck',11.43,-6,length=1.4)
cue('rack',12.91,1)
cue('wind',12.85,-11,length=3.59,attack=.4)
cue('select',14.78,-6)
cue('suck',14.37,-6,length=1.86,fade=.17)
cue('pump',16.34,2,speed=.83)
cue('slam',16.41,-4,speed=.81)
cue('rip',17.24,-5,pan=.52)
cue('shield',18.77,-4)
cue('pump',19.55,1)
cue('burst',19.98,2,pan=.42)
cue('boom',20.26,-3,speed=1.16)
cue('rip',20.85,-1)
cue('shot',21.06,-4)
cue('boom',21.68,-1,speed=.86)
cue('suck',21.19,-5,length=1.47)
cue('slam',22.64,-1)
cue('blast',22.65,-5,speed=.75)
out[-24000:]*=np.linspace(1,0,24000)[:,None]
sp.run(['ffmpeg','-y','-v','error','-f','f32le','-ac','2','-ar','48000','-i','-','-af','volume=3dB,alimiter=limit=0.81:attack=4:release=92:level=0:latency=1','-c:a','pcm_s24le','mix.wav'],input=out.astype('<f4').tobytes(),check=True)
