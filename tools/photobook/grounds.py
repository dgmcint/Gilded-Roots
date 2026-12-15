# painted boards and black lacquer, as gray pictures to be colored
import numpy as np
from scipy import ndimage as nd
from PIL import Image
H,W=1050,1350;rg=np.random.default_rng(3);n=lambda *q:(lambda z:z/z.std())(nd.gaussian_filter(rg.normal(size=(H,W)),q if len(q)>1 else q[0]))
yy,xx=np.mgrid[0:H,0:W];wv=n(60,8)*3
h=n(90,1.2)*.5+n(40,2.6)*.6+np.sin((xx+wv*3)*.16+2.4*np.sin(xx*.013))*.35
B=[0,268,540,806,1084,1350]
gap=np.zeros((H,W))
for b in B[1:-1]: e=np.abs(xx-b-n(120,6)*.8);h-=np.exp(-(e/2.2)**2)*7;gap=np.maximum(gap,np.exp(-(e/2.6)**2))
br=n(1.1,26)*.45+n(2,60)*.4   # strokes of the old paint, across the grain
h+=br;gy,gx=np.gradient(nd.gaussian_filter(h,.7));l=.86+.20*(gx*.5+gy*.6)+.030*n(30)+.018*n(1);l*=1-.55*gap
for i in range(5): m=(xx>=B[i])&(xx<B[i+1]);l[m]*=1+rg.uniform(-.035,.035)
cr=np.abs(nd.gaussian_filter(rg.normal(size=(H,W)),(9,2.2)));cr=(cr/cr.std()<.010)&(n(40)>.4);l=np.where(nd.gaussian_filter(cr.astype(float),.5)>.35,l*.62,l)
Image.fromarray((np.clip(l,0,1)*255).astype(np.uint8)).save('img/pwood.webp',quality=76,method=6)
