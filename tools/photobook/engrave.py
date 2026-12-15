# a Baroque title-page portal: modeled as relief, lit, then cut as copperplate lines
import numpy as np,math
from scipy import ndimage as nd
from PIL import Image
S=2;W,H=800,820;Y,X=np.mgrid[0:H*S,0:W*S]/S;h=np.zeros_like(X);own=np.zeros_like(X)
def add(z,m=None):
    global h;m=z>0 if m is None else m;h=np.where(m&(z>h),z,h)
def box(x0,y0,x1,y1,z,r=5):
    d=np.minimum(np.minimum(X-x0,x1-X),np.minimum(Y-y0,y1-Y));t=np.clip(d/r,0,1);add(np.where(d>0,z-r+r*np.sqrt(1-(1-t)**2),0))
def mold(x0,x1,y,hh,z,kind=1):
    t=(Y-y)/hh;m=(t>=0)&(t<=1)&(X>=x0)&(X<=x1);p=np.sqrt(np.clip(1-(2*t-1)**2,0,1)) if kind==1 else (t if kind==2 else 1-t);add(np.where(m,z+hh*.8*p,0))
# entablature
box(40,168,760,186,30);mold(34,766,186,12,26,3);box(52,198,748,228,18,3);mold(48,752,228,9,20)
for i in range(47): box(57+i*14.8,230,65+i*14.8,238,32,2)
# frieze of running leaves
for i in range(23):
    cx=78+i*28;s=1 if i%2 else -1
    for k in range(7):
        a=s*(.5+k*.42);x=cx+math.cos(a)*(9-k*.7);y=213+math.sin(a)*(9-k*.7)*s*.9;q=np.hypot(X-x,(Y-y));add(np.where(q<4.4,22+7*np.sqrt(np.clip(1-(q/4.4)**2,0,1)),0))
# broken pediment scrolls and center cartouche
for s in(1,-1):
    for t in np.linspace(0,1,190):
        if t<.62: u=t/.62;x=400+s*(318-205*u);y=160-70*math.sin(u*1.45);r=11
        else: u=(t-.62)/.38;a=-1.9+u*8.6;rr=27*(1-u)**.8+3;x=400+s*(113+6-math.cos(a+1.9)*0-rr*math.sin(a)*1.0-12);y=112+rr*math.cos(a)*-1+8;r=9*(1-.45*u)
        q=np.hypot(X-x,Y-y);sl=q<r;h[sl]=np.maximum(h[sl],34+r*1.1*np.sqrt(1-(q[sl]/r)**2))
def ell(cx,cy,a,b,z,d): q=((X-cx)/a)**2+((Y-cy)/b)**2;add(np.where(q<1,z+d*np.sqrt(np.clip(1-q,0,1)),0))
for k in range(22):
    a=k*2*math.pi/22;ell(400+60*math.cos(a),96+68*math.sin(a),13,13,40,12)
ell(400,96,54,62,44,10);q=((X-400)/40)**2+((Y-96)/47)**2;h=np.where(q<1,42+6*(1-q),h)
for s in(1,-1):   # garlands hanging from the cartouche
    for t in np.linspace(0,1,26): x=400+s*(58+t*70);y=138+22*math.sin(t*math.pi)*1.0-2;r=7.5+3*math.sin(t*math.pi);q=np.hypot(X-x-2*math.sin(t*50),Y-y-2*math.cos(t*41));sl=q<r;h[sl]=np.maximum(h[sl],40+r*np.sqrt(1-(q[sl]/r)**2))
# twisted columns with a vine in the hollow
for cx in(118,682):
    R=33;d=1 if cx<400 else -1;m=(Y>268)&(Y<690);ph=(Y-268)/422*5.2*2*math.pi*d;off=7*np.sin(ph);q=(X-cx-off)/ (R*(.90+.04*np.cos(2*ph)));tw=np.arcsin(np.clip(q,-1,1));roll=.5+.5*np.cos(tw*1.0*d*d-ph*1.0+tw*1.3);z=8+R*np.sqrt(np.clip(1-q*q,0,1))*(.80+.26*roll);add(np.where(m&(np.abs(q)<1),z,0))
    for k in range(34):
        yy=278+k*12.1;p=(yy-268)/422*5.2*2*math.pi*d;x=cx+7*math.sin(p)+R*.62*math.sin(p*1+1.2);v=math.cos(p+1.2)
        if v>-.25:
            for e in(-1,1): q=np.hypot((X-x-e*4.5),(Y-yy-e*2));add(np.where(q<5.2,30+8*np.sqrt(np.clip(1-(q/5.2)**2,0,1)),0))
    mold(cx-40,cx+40,258,12,30);mold(cx-37,cx+37,690,11,30);mold(cx-44,cx+44,701,13,30);box(cx-48,714,cx+48,732,34,4)
    # leafy capital
    for r0,(yy,n,ww,hh) in enumerate(((250,5,15,24),(240,4,17,26))):
        for k in range(n): ell(cx+(k-(n-1)/2)*(74/n),yy,ww*.62,hh*.62,26+r0*5,13)
    for s in(1,-1): ell(cx+s*36,243,11,10,38,9)
box(34,732,766,748,30);mold(28,772,748,14,24);box(44,762,756,794,20,4);mold(28,772,794,16,28,2)
for x0,x1 in((70,166),(634,730)): box(x0,768,x1,789,27,4)
for i in range(13): ell(204+i*32.6,778,12,9,22,7)
hs=nd.gaussian_filter(h,.8*S);gy,gx=np.gradient(hs,1/S);nz=1/np.sqrt(1+gx**2+gy**2);lit=np.clip((.55*gx+.62*gy+.60)*nz*-1+0,-1,1);lit=np.clip((-.50*-gx*-1+0)*0+(.50*gx+.58*gy+.64)*nz,0,1);ao=np.clip((nd.gaussian_filter(h,9*S)-h)*.030,0,.5);tone=np.clip(lit*1.12-ao,0,1);on=h>1
sh=nd.gaussian_filter((np.roll(np.roll(on,7*S,0),8*S,1)&~on).astype(float),1.4);rng=np.random.default_rng(2);wb=nd.gaussian_filter(rng.normal(size=h.shape),(6,60));wb/=wb.std()
# burin lines follow the form: spacing fixed, width set by the shade
def lines(phase,dark,g): w=np.clip(dark,0,1);w=np.where(w<.05,-1,w);c=np.abs(((phase/g)%1)-.5)*2;return np.clip((w-c)*g*S*.62+.5,0,1)
dk=1-tone;u=Y+.30*hs*1.0+.5*wb;a=lines(u,(dk-.16)*1.02,3.3)*on;b=lines(X*.62-Y*.78+.25*hs,(dk-.52)*1.15,3.5)*on;c=lines(u,sh*.62,3.3)*(~on);ed=np.hypot(*np.gradient(nd.gaussian_filter(h,.7*S)));e=np.clip(ed*.55-.75,0,1);e=np.maximum(e,nd.gaussian_filter((nd.binary_dilation(on,iterations=2)&~on).astype(float),.6)*1.2)
ink=np.clip(np.maximum.reduce([a,b,c*.9,e]),0,1);ink*=np.clip(1.03-.05*np.clip(wb,0,3),.7,1);o=np.zeros(h.shape+(4,),np.uint8);o[...,:3]=(34,24,18);o[...,3]=(ink*255).astype(np.uint8);Image.fromarray(o,'RGBA').save('img/portal.webp',quality=70,method=6);b0=Image.new('RGB',(W*S,H*S),(240,228,202));i=Image.fromarray(o,'RGBA');b0.paste(i,(0,0),i);b0.resize((W,H),3).save('/tmp/por.png')
