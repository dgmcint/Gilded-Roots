# height fields for metal fittings (original designs): shape, relief, engraving
import numpy as np, math, cairocffi as cairo
from scipy import ndimage as nd
N=900
def canvas(n=N): 
    s=cairo.ImageSurface(cairo.FORMAT_A8,n,n);c=cairo.Context(s);c.scale(n/100,n/100);c.set_line_cap(1);c.set_line_join(1);return s,c
def arr(s):
    s.flush();h,w=s.get_height(),s.get_width();return np.frombuffer(s.get_data(),np.uint8).reshape(h,s.get_stride())[:,:w].astype(np.float32)/255
def mask(f,n=N): s,c=canvas(n);f(c);return arr(s)
def bevel(m,w):  # w in units of 100
    d=nd.distance_transform_edt(m>.5)/ (m.shape[0]/100);t=np.clip(d/w,0,1);return np.sqrt(np.clip(1-(1-t)**2,0,1))
def groove(m,depth,w): return -depth*nd.gaussian_filter(m,m.shape[0]/100*w)
Y,X=np.mgrid[0:N,0:N]/(N/100.)
def dome(cx,cy,r,h,p=2.): 
    q=np.clip(1-((X-cx)**2+(Y-cy)**2)/r**2,0,1);return h*q**(1/p)
def torus(cx,cy,r,w,h): 
    d=np.hypot(X-cx,Y-cy)-r;return h*np.sqrt(np.clip(1-(d/w)**2,0,1))
def beads(pts,r,h):
    o=np.zeros_like(X)
    for x,y in pts: o=np.maximum(o,dome(x,y,r,h))
    return o
def spiral(c,x,y,a,r,turn,n=2.1,w=1.1,leaf=True):
    # engraved scroll with small leaves; a = start heading
    px,py=x,y;k=0;L=[];steps=90
    for i in range(steps):
        t=i/steps;a+=turn*(math.pi*n/steps);s=r*(1-t)**1.05*.042;nx,ny=px+math.cos(a)*s,py+math.sin(a)*s;L.append((px,py,a,t));px,py=nx,ny
    c.set_line_width(w);c.move_to(*L[0][:2]);[c.line_to(*q[:2]) for q in L];c.stroke()
    if leaf:
        for j in(12,26,40,54,66):
            x0,y0,b,t=L[j];
            b-=turn*1.0;l=r*.36*(1-t)**.7
            c.move_to(x0,y0);c.curve_to(x0+math.cos(b-.5)*l*.6,y0+math.sin(b-.5)*l*.6,x0+math.cos(b-.25)*l,y0+math.sin(b-.25)*l,x0+math.cos(b)*l*1.25,y0+math.sin(b)*l*1.25)
            c.curve_to(x0+math.cos(b+.3)*l,y0+math.sin(b+.3)*l,x0+math.cos(b+.6)*l*.5,y0+math.sin(b+.6)*l*.5,x0,y0);c.fill()
    c.new_path();c.arc(px,py,r*.06,0,7);c.fill()
def corner():
    def sil(c):
        c.move_to(2,2);c.line_to(96,2);c.curve_to(98,10,92,14,86,14);c.curve_to(90,22,82,28,75,24);c.curve_to(73,32,64,34,60,40)
        c.curve_to(64,50,56,58,50,50);c.curve_to(58,56,50,64,40,60);c.curve_to(34,64,32,73,24,75);c.curve_to(28,82,22,90,14,86);c.curve_to(14,92,10,98,2,96);c.close_path();c.fill()
        c.set_operator(cairo.OPERATOR_DEST_OUT)
        for x,y in((79,19),(19,79)): c.new_path();c.arc(x,y,2.1,0,7);c.fill()
    m=mask(sil);h=3.2*bevel(m,2.2)
    edge=nd.distance_transform_edt(m>.5)/(N/100);h+=.9*np.exp(-((edge-3.4)/.55)**2)
    def eng(c):
        for sw in(0,1):
            c.save()
            if sw: c.transform(cairo.Matrix(0,1,1,0,0,0))
            spiral(c,47,13,.35,23,-1,2.3,1.0);spiral(c,47,15,.5,27,1,2.2,1.0);spiral(c,66,12,.5,15,-1,2.2,.8);spiral(c,44,28,.75,18,1,2.2,.9)
            c.restore()
        c.set_line_width(.5)
    e=mask(eng);h+=groove(e,1.5,.16)
    # ground between the engraving is matted with tiny punches
    r=np.random.default_rng(3);p=np.zeros_like(X);pts=r.integers(0,N,(5200,2));p[pts[:,0],pts[:,1]]=1;p=nd.gaussian_filter(p,2.1)*28;free=(nd.gaussian_filter(e,6)<.12)&(edge>5.2)&(np.hypot(X-27,Y-27)>19.5);h-=np.clip(p,0,1)*.4*free*m
    h=np.maximum(h,np.where(np.hypot(X-27,Y-27)<18.5,4.0,0)*bevel((np.hypot(X-27,Y-27)<18.5).astype(float),1.2));h=np.maximum(h,np.where(np.hypot(X-27,Y-27)<18,3.6+torus(27,27,16.2,1.5,2.1),0));h=np.where(np.hypot(X-27,Y-27)<13.5,np.maximum(h,3.8+dome(27,27,13.5,13,1.75)),h)
    h=np.maximum(h,beads([(27+16.2*math.cos(t),27+16.2*math.sin(t)) for t in np.arange(0,6.283,6.283/30)],1.45,6.4)*(m>.5))
    for x,y in((88,8),(8,88),(8,8)): h=np.maximum(h,np.where(np.hypot(X-x,Y-y)<2.9,3.+dome(x,y,2.9,2.3),0))
    return m,h
def center():
    A=np.arctan2(Y-50,X-50);R=np.hypot(X-50,Y-50);e=37+6*np.abs(np.cos(4*A))**.7+3.2*np.abs(np.cos(8*A))
    m=(R<e).astype(np.float32)
    for k in range(8):
        t=k*math.pi/4+math.pi/8;m[np.hypot(X-50-31*math.cos(t),Y-50-31*math.sin(t))<2.5]=0
    m=nd.gaussian_filter(m,1.2);h=3.2*bevel(m,2.2);ed=nd.distance_transform_edt(m>.5)/(N/100);h+=.9*np.exp(-((ed-3.3)/.5)**2)
    def eng(c):
        for k in range(8):
            c.save();c.translate(50,50);c.rotate(k*math.pi/4);c.set_line_width(.8)
            for s in(1,-1): c.move_to(23,0);c.curve_to(29,s*1,33,s*6,29,s*7.5);c.curve_to(26,s*8,26,s*5,28.5,s*4.6);c.stroke()
            c.move_to(30,0);c.curve_to(33,-2.6,37,-1.5,40,0);c.curve_to(37,1.5,33,2.6,30,0);c.fill();c.restore()
    h+=groove(mask(eng),1.6,.16);
    h=np.where(R<22,np.maximum(h,4.2*bevel((R<22).astype(float),1.4)),h);h=np.maximum(h,np.where(R<22,3.8+torus(50,50,19.4,1.8,2.4),0));h=np.maximum(h,beads([(50+19.4*math.cos(t),50+19.4*math.sin(t)) for t in np.arange(0,6.283,6.283/36)],1.6,6.9))
    d=R<16.5;g=np.abs(np.cos(6*A));h=np.where(d,np.maximum(h,4+dome(50,50,16.5,15,1.7)-(.9*(1-g)**4)*np.clip((R-5)/6,0,1)),h);h=np.where(R<4.4,np.maximum(h,19+dome(50,50,4.4,2.4)),h)
    for k in range(4):
        t=k*math.pi/2+math.pi/4;x,y=50+36*math.cos(t),50+36*math.sin(t);h=np.maximum(h,np.where(np.hypot(X-x,Y-y)<2.6,3+dome(x,y,2.6,2.2),0))
    return m,h
def clasp():   # metal parts only: strap end, hinged hook and catch plate (fore-edge at right)
    def sil(c):
        c.move_to(4,36);c.curve_to(8,31,14,33,18,31);c.line_to(52,31);c.curve_to(56,31,57,35,60,36);c.line_to(84,38);c.curve_to(92,39,95,44,95,50);c.curve_to(95,56,92,61,84,62);c.line_to(60,64);c.curve_to(57,65,56,69,52,69);c.line_to(18,69);c.curve_to(14,67,8,69,4,64);c.curve_to(9,60,7,55,2,50);c.curve_to(7,45,9,40,4,36);c.fill()
    m=mask(sil);h=3.4*bevel(m,1.9);ed=nd.distance_transform_edt(m>.5)/(N/100);h+=.8*np.exp(-((ed-3)/.45)**2)
    def eng(c):
        spiral(c,13,50,-.75,23,1,2.2,.8);spiral(c,13,50,.75,23,-1,2.2,.8);spiral(c,30,50,-.7,21,1,2.2,.8);spiral(c,30,50,.7,21,-1,2.2,.8);c.set_line_width(.6);c.move_to(49,33);c.line_to(49,67);c.move_to(51,33);c.line_to(51,67);c.stroke()
        for y in(43,50,57): c.move_to(64,y);c.line_to(78,y)
        c.stroke()
    h+=groove(mask(eng),1.5,.15)
    for i,y in enumerate(range(33,67,7)):
        b=(np.abs(X-56.5)<3.0)&(Y>y)&(Y<y+6.4);h=np.where(b,np.maximum(h,2.5+5.2*np.sqrt(np.clip(1-((X-56.5)/3.0)**2,0,1))),h)
    for x,y in((11,40),(11,60),(43,38),(43,62)): h=np.maximum(h,np.where(np.hypot(X-x,Y-y)<2.4,3+dome(x,y,2.4,2.2),0))
    q=np.hypot(X-86,Y-50);h=np.where(q<5.5,np.maximum(h,3.4+dome(86,50,5.5,5.5,1.8)),h)
    return np.maximum(m,(h>2.4)*1.),h
def nail():
    R=np.hypot(X-50,Y-50);A=np.arctan2(Y-50,X-50);m=(R<40*(1+.02*np.cos(3*A)+.015*np.sin(5*A))).astype(np.float32);return m,dome(50,50,41,20,1.6)
