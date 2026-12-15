# woven strip cloth and glazed tile, as seamless pictures
import numpy as np,tiles,io,subprocess
from scipy import ndimage as nd
from PIL import Image
from playwright.sync_api import sync_playwright
def ras(k,px,reps):
    w,h,b=tiles.T[k];
    with sync_playwright() as p:
        br=p.chromium.launch();pg=br.new_page(viewport={'width':w*reps[0],'height':h*reps[1]},device_scale_factor=px);pg.set_content(f'<body style="margin:0;background:url(\'data:image/svg+xml,'+__import__("urllib.parse").parse.quote(f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}">{b}</svg>')+'\')">');d=pg.screenshot();br.close()
    return np.asarray(Image.open(io.BytesIO(d)).convert('RGB')).astype(np.float32)/255
rng=np.random.default_rng(1);g=lambda s,q:(lambda z:z/z.std())(nd.gaussian_filter(rng.normal(size=s),q,mode='wrap'))
a=ras('kenc',3,(2,1));H,W=a.shape[:2];yy,xx=np.mgrid[0:H,0:W];a=a*np.array([.90,.86,.86])+.035
jit=(g((H,W),(1,14))*1.1).round().astype(int);a=a[np.clip(yy+jit,0,H-1),xx]
# weft-faced weave: fine crosswise threads that ripple over the warp
wy=(yy%4)/4;th=np.sin(np.pi*wy)**.8;warp=np.cos(2*np.pi*(xx/6+(yy//4%2)*.5));l=.60+.42*th*(.80+.20*warp)+.045*g((H,W),(0.6,9))+.05*g((H,W),30);sl=72*3;e=np.minimum(xx%sl,sl-1-xx%sl);l*=1-.45*np.exp(-(e/3.)**2);col=a*(1+.07*g((H//4+1,W),(.01,40)).repeat(4,0)[:H])[...,None];Image.fromarray((np.clip(col*l[...,None]*1.10,0,1)*255).astype(np.uint8)).save('img/kente.webp',quality=80,method=6)
a=ras('tal',2,(4,4));H,W=a.shape[:2];yy,xx=np.mgrid[0:H,0:W];T=240;dx,dy=g((H,W),5)*1.3,g((H,W),5)*1.3;a=np.stack([nd.map_coordinates(a[...,c],[yy+dy,xx+dx],order=1,mode='wrap') for c in range(3)],-1)
a=nd.gaussian_filter(a,(1.1,1.1,0));blue=np.clip((a[...,2]-a[...,0])*1.6,0,1)[...,None];a=a*(1+blue*(.16*g((H,W),7)+.10*g((H,W),2))[...,None]);a=a*np.array([.97,.955,.90])
ex=np.minimum(xx%T,T-1-xx%T);ey=np.minimum(yy%T,T-1-yy%T);ed=np.minimum(ex,ey);hgt=np.sqrt(np.clip(1-(1-np.clip(ed/9,0,1))**2,0,1))*6+g((H,W),13)*.9+g((H,W),3)*.10;tx,ty=xx//T,yy//T;r2=np.random.default_rng(4);t1,t2=r2.normal(size=(4,4))*.012,r2.normal(size=(4,4))*.012;gy,gx=np.gradient(hgt);gx=gx+t1[ty,tx];gy=gy+t2[ty,tx];nz=1/np.sqrt(1+gx**2+gy**2);df=np.clip((-.45*-gx*-1-.0)*0+(.45*-gx*-1*0)+(-.42*-gx-.55*-gy*1+.72)*nz,0,1.3);df=(.42*gx+.55*gy+.72)*nz;sp=np.clip((.36*gx+.42*gy+.91)*nz,0,1)
win=np.clip(nd.gaussian_filter(((xx%T>38)&(xx%T<92)&(yy%T>30)&(yy%T<100)).astype(float),16,mode='wrap'),0,1)*(.10+.5*np.abs(t1[ty,tx])*10)
s=sp**60*.16+win*.35;cr=g((H,W),2.2);cr=np.abs(cr)<.012;tone=(1+np.random.default_rng(8).normal(size=(4,4))*.035)[ty,tx];o=a*(.40+.80*df)[...,None]*tone[...,None]+s[...,None];o=np.where(cr[...,None],o*.93,o);gm=ed<3.4;o=np.where(gm[...,None],np.array([.62,.57,.48])*(1+.07*g((H,W),1.2))[...,None]*(.72+.28*ed/3.4)[...,None],o);Image.fromarray((np.clip(o,0,1)*255).astype(np.uint8)).save('img/tala.webp',quality=82,method=6)
