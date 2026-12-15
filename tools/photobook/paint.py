# turns the flat band drawings into painted ones: hand-drawn edges, uneven pigment, leaf gold
import io,numpy as np,tiles
from urllib.parse import quote
from scipy import ndimage as nd
from PIL import Image
from playwright.sync_api import sync_playwright
def run(p,k,reps,gold=1,seed=1,px=4):
    w,h,b=tiles.T[k];w2,h2=w*reps[0],h*reps[1];br=p.chromium.launch();pg=br.new_page(viewport={'width':w2,'height':h2},device_scale_factor=px);pg.set_content(f"<body style=\"margin:0;background:transparent url('data:image/svg+xml,"+quote(f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}">{b}</svg>')+"')\">");im=np.asarray(Image.open(io.BytesIO(pg.screenshot(omit_background=True))).convert('RGBA')).astype(float)/255;br.close()
    rg=np.random.default_rng(seed);H,W=im.shape[:2];n=lambda q:(lambda z:z/z.std())(nd.gaussian_filter(rg.normal(size=(H,W)),q,mode='wrap'));yy,xx=np.mgrid[0:H,0:W];dx,dy=n(7)*1.5+n(2.5)*.5,n(7)*1.5+n(2.5)*.5;im=np.stack([nd.map_coordinates(im[...,c],[yy+dy,xx+dx],order=1,mode='wrap') for c in range(4)],-1);c=im[...,:3]/np.maximum(im[...,3:],1e-3)*0+im[...,:3]
    mx,mn=c.max(-1),c.min(-1);gd=(c[...,0]>.62)&(c[...,1]>.45)&(c[...,1]<.75)&(c[...,2]<.42) if gold else np.zeros((H,W),bool);g=nd.gaussian_filter(gd.astype(float),1.0,mode='wrap')
    gray=c.mean(-1,keepdims=True);c=gray+(c-gray)*.80;c=c*(1+.055*n(1)+.085*n(8)+.05*n(30))[...,None];c=c*np.array([1,.975,.93]);e=np.hypot(*[nd.sobel(gray[...,0],a,mode='wrap') for a in(0,1)]);c=c*(1-.16*np.clip(nd.gaussian_filter(e,1.6,mode='wrap'),0,1))[...,None]
    hg=nd.gaussian_filter(g,2.2,mode='wrap')*9+n(5)*.35+n(16)*1.5;gy,gx=np.gradient(hg);nz=1/np.sqrt(1+gx**2+gy**2);df=(.45*gx+.55*gy+.68)*nz;rf=np.clip(.55+.8*gy+.35*gx+.17*n(26),0,1);sp=np.clip((.4*gx+.5*gy+.78)*nz,0,1)**24;G=np.stack([.56+.42*rf,.38+.44*rf,.12+.28*rf],-1)*np.clip(.6+.5*df,0,1.2)[...,None]+sp[...,None]*.3;wr=np.clip(n(1.7)-2.0,0,1)[...,None];G=G*(1-wr)+wr*np.array([.5,.2,.1]);c=c*(1-g[...,None])+G*g[...,None]
    a=im[...,3]*np.clip(1-.06*np.clip(n(2)-.8,0,3),.5,1);o=Image.fromarray((np.clip(np.dstack([c,a]),0,1)*255).astype(np.uint8),'RGBA');o=o.resize((W//2,H//2),3);o.save(f'img/w-{k}.webp',quality=82,method=6)
    if k!='min': o.transpose(Image.ROTATE_270).save(f'img/w-{k}v.webp',quality=82,method=6)
    return o
with sync_playwright() as p:
    L=[run(p,'per',(4,1)),run(p,'eth',(6,1),0),run(p,'vik',(6,1))]
S=Image.new('RGB',(960,330),(240,228,200));y=6
for o in L: S.paste(o,(0,y),o);y+=o.height+8
S.save('/tmp/pt.png')
