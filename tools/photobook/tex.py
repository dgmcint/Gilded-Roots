import numpy as np,cv2
from scipy.spatial import cKDTree
rng=np.random.default_rng(5);W,H=1620,1260
def noise(sx,sy,seed):
    r=np.random.default_rng(seed).random((H//sy+3,W//sx+3)).astype(np.float32);return cv2.resize(r,(W,H),interpolation=cv2.INTER_CUBIC)
yy,xx=np.mgrid[0:H,0:W].astype(np.float32)
# leather: pebbled cells with creases
n=15000;p=rng.random((n,2))*[W+40,H+40]-20
wx=xx+9*(noise(40,40,1)-.5)*2;wy=yy*1.0+9*(noise(40,40,2)-.5)*2
d,_=cKDTree(p*[1,.8]).query(np.stack([wx.ravel(),wy.ravel()*.8],1),k=2,workers=-1)
e=(d[:,1]-d[:,0]).reshape(H,W).astype(np.float32);h=np.clip(e/5.5,0,1)**.6;h=cv2.GaussianBlur(h,(0,0),1.1)
gx=cv2.Sobel(h,cv2.CV_32F,1,0);gy=cv2.Sobel(h,cv2.CV_32F,0,1)
l=.80+.10*(h-.5)-.10*(gx+gy)+.10*(noise(260,220,3)-.5)+.03*(noise(3,3,4)-.5)
v=1-.28*np.clip(np.hypot((xx-W/2)/W,(yy-H/2)/H)-.28,0,1)/.43
cv2.imwrite('img/leather.jpg',np.clip(l*v*255,0,255).astype(np.uint8),[1,62])
# linen weave
a=(noise(60,2,6)-.5)+(noise(2,60,7)-.5);w=np.where(((xx//3+yy//3)%2)>0,.03,-.03)
cv2.imwrite('img/linen.jpg',np.clip((.91+.16*a+w+.05*(noise(300,300,8)-.5))*255,0,255).astype(np.uint8),[1,58])
# parchment and paper: faint blotches, darker edges
b=sum(noise(s,s,s)*k for s,k in((400,.5),(170,.28),(60,.14),(14,.08)))
ed=np.minimum(np.minimum(xx,W-xx),np.minimum(yy,H-yy));edge=np.exp(-ed/(60+60*noise(90,90,11)))
g=(.965+.075*(b-.5)-.16*edge+.015*(noise(2,2,12)-.5))
g=g/np.percentile(g,62)
cv2.imwrite('img/parch.jpg',np.clip(cv2.resize(g,(1080,840),interpolation=cv2.INTER_AREA)*255,0,255).astype(np.uint8),[1,60])

q=sum(noise(s,s,70+s)*k for s,k in((46,.45),(20,.35),(9,.2)));q=np.clip((q-.40)/.2,0,1);q=.52+.48*q
cv2.imwrite('img/calf.jpg',np.clip(cv2.resize(q*l/l.max()*v,(1080,840),interpolation=cv2.INTER_AREA)*255,0,255).astype(np.uint8),[1,60])
