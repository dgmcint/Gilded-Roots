# folk-painting kit for the heritage styles: loaded-brush strokes, flowers and scrolls, all composed here
import math,random,numpy as np,cairocffi as ca
from scipy import ndimage as nd
from PIL import Image
mix=lambda a,b,t:tuple(x+(y-x)*t for x,y in zip(a,b))
hx=lambda s:tuple(int(s[i:i+2],16)/255 for i in(0,2,4))
class Art:
    def __init__(s,w,h,sc=2,seed=1):
        s.w,s.h,s.sc=w,h,sc;s.im=ca.ImageSurface(ca.FORMAT_ARGB32,int(w*sc),int(h*sc));s.c=ca.Context(s.im);s.c.scale(sc,sc);s.gs=ca.ImageSurface(ca.FORMAT_A8,int(w*sc),int(h*sc));s.g=ca.Context(s.gs);s.g.scale(sc,sc);s.r=random.Random(seed);s.seed=seed
        for c in(s.c,s.g):c.set_line_cap(1);c.set_line_join(1)
    def curve(s,p0,p1,p2,p3,n=70):
        o=[]
        for i in range(n+1):
            t=i/n;u=1-t;o.append(tuple(u**3*a+3*u*u*t*b+3*u*t*t*c+t**3*d for a,b,c,d in zip(p0,p1,p2,p3)))
        return o
    def hook(s,x,y,a,L,turn,n=80,curl=1.):
        """a path that tightens as it goes, like a hand turning the wrist"""
        o=[(x,y)]
        for i in range(n):
            t=i/n;a+=turn*(.35+2.2*curl*t*t)*2.6/n;st=L/n*(1-.45*t);x+=math.cos(a)*st;y+=math.sin(a)*st;o.append((x,y))
        return o
    def stroke(s,P,W,c1,c2,prof='comma',edge=None,gold=False,al=1.,bristle=1.):
        """one loaded-brush stroke along P: c1 on one side of the brush blending to c2 on the other"""
        n=len(P)-1;c=s.c;m=16;T=[]
        for i in range(n+1):
            x0,y0=P[max(0,i-1)];x1,y1=P[min(n,i+1)];d=math.hypot(x1-x0,y1-y0) or 1;T.append((-(y1-y0)/d,(x1-x0)/d))
        def wd(t):
            if prof=='comma':return W*min(1,math.sqrt(max(0,1-(1-min(1,t/.10))**2)))*(1-t)**.78*1.06
            if prof=='leaf':return W*math.sin(math.pi*min(1,max(0,t))**.80)**.9
            if prof=='s':return W*math.sin(math.pi*t)**.75
            if prof=='vine':return W*(1-.72*t)
            return W
        pt=lambda i,v:(P[i][0]+T[i][0]*v*wd(i/n)/2,P[i][1]+T[i][1]*v*wd(i/n)/2)
        if gold:
            g=s.g;g.save();g.set_operator(ca.OPERATOR_DEST_OUT);g.move_to(*pt(0,1));[g.line_to(*pt(i,1)) for i in range(n+1)];[g.line_to(*pt(i,-1)) for i in range(n,-1,-1)];g.close_path();g.set_source_rgba(0,0,0,1);g.set_line_width(2.4);g.stroke();g.restore();g.move_to(*pt(0,1));[g.line_to(*pt(i,1)) for i in range(n+1)];[g.line_to(*pt(i,-1)) for i in range(n,-1,-1)];g.close_path();g.set_source_rgba(0,0,0,1);g.fill();return P[-1]
        g=s.g;g.save();g.set_operator(ca.OPERATOR_DEST_OUT);g.move_to(*pt(0,1));[g.line_to(*pt(i,1)) for i in range(n+1)];[g.line_to(*pt(i,-1)) for i in range(n,-1,-1)];g.close_path();g.set_source_rgba(0,0,0,al);g.fill();g.restore()
        br=[s.r.uniform(-.055,.055)*bristle for _ in range(m)]
        for j in range(m):
            v0=-1+2*j/m;v1=-1+2*(j+1)/m;q=(j+.5)/m;k=q*q*(3-2*q);col=mix(c1,c2,k);col=tuple(max(0,min(1,x*(1+br[j]))) for x in col);c.move_to(*pt(0,v0));[c.line_to(*pt(i,v0)) for i in range(n+1)];[c.line_to(*pt(i,v1)) for i in range(n,-1,-1)];c.close_path();c.set_source_rgba(*col,al);c.fill_preserve();c.set_line_width(.3);c.stroke()
        if edge: c.move_to(*pt(0,1));[c.line_to(*pt(i,1)) for i in range(n+1)];[c.line_to(*pt(i,-1)) for i in range(n,-1,-1)];c.close_path();c.set_source_rgba(*edge[0],edge[2] if len(edge)>2 else 1);c.set_line_width(edge[1]);c.stroke()
        return P[-1]
    def dot(s,x,y,r,col,gold=False):
        c=s.g if gold else s.c;c.new_path();c.save();c.translate(x,y);c.rotate(s.r.uniform(0,3));c.scale(1,s.r.uniform(.86,1));c.arc(0,0,r*s.r.uniform(.92,1.08),0,7);c.restore()
        c.set_source_rgba(0,0,0,1) if gold else c.set_source_rgb(*col);c.fill()
    def line(s,P,w,col,al=.95,taper=.35):
        c=s.c;n=len(P)-1
        for i in range(n): c.move_to(*P[i]);c.line_to(*P[i+1]);t=i/n;c.set_line_width(w*(taper+(1-taper)*math.sin(math.pi*min(1,.15+t*.85))**.6));c.set_source_rgba(*col,al);c.stroke()
    def finish(s,matte=.06,gold=((.56,.38,.12),(.98,.82,.42)),mirror=False,wob=.8,impasto=.5,blend=1.):
        s.im.flush();s.gs.flush();H,W=s.im.get_height(),s.im.get_width();A=np.frombuffer(s.im.get_data(),np.uint8).reshape(H,s.im.get_stride()//4,4)[:,:W].astype(np.float32)/255;A=A[...,[2,1,0,3]].copy();G=np.frombuffer(s.gs.get_data(),np.uint8).reshape(H,s.gs.get_stride())[:,:W].astype(np.float32)/255
        if mirror:
            h=W//2;A[:,h:]=A[:,:W-h][:,::-1];G[:,h:]=G[:,:W-h][:,::-1]
        rg=np.random.default_rng(s.seed);n=lambda q:(lambda z:z/z.std())(nd.gaussian_filter(rg.normal(size=(H,W)),q))
        if wob:
            yy,xx=np.mgrid[0:H,0:W];dx,dy=n(9*s.sc/2)*wob,n(9*s.sc/2)*wob;A=np.stack([nd.map_coordinates(A[...,k],[yy+dy,xx+dx],order=1) for k in range(4)],-1);G=nd.map_coordinates(G,[yy+dy,xx+dx],order=1)
        rgb=np.clip(A[...,:3]/np.maximum(A[...,3:],1e-3),0,1);al=A[...,3];lum=rgb.mean(-1)
        rgb=rgb*(1+matte*(.5*n(.9)+.8*n(4)+.7*n(24)))[...,None]
        # the thickness of the paint: light catches the ridges left by the brush
        hg=nd.gaussian_filter(al,1.1)*1.4+nd.gaussian_filter(lum*al,.8)*2.2+n((.7))*.05;gy,gx=np.gradient(hg);li=np.clip((-.5*-gx-.6*-gy*-1*-1)*0+(.45*gx+.55*gy),-.6,.6)*impasto;rgb=np.clip(rgb*(1+li[...,None]*1.5)+np.clip(li,0,1)[...,None]*.10,0,1)
        m=G;g2=nd.gaussian_filter(G,1.0*s.sc)*2.2+n(3)*.07+n(14)*.34;gy,gx=np.gradient(g2*s.sc*.8);nz=1/np.sqrt(1+gx**2+gy**2);df=(.45*gx+.55*gy+.66)*nz;rf=np.clip(.5+.8*gy+.4*gx+.2*n(22)+.06*n(1.2),0,1)[...,None];gc=(np.array(gold[0])*(1-rf)+np.array(gold[1])*rf)*np.clip(.62+.5*df,0,1.25)[...,None]+(np.clip((.4*gx+.5*gy+.78)*nz,0,1)**22)[...,None]*.28
        o=np.dstack([rgb*(1-m[...,None])+np.clip(gc,0,1)*m[...,None],al*blend+m*(1-al*blend)]);return Image.fromarray((np.clip(o,0,1)*255).astype(np.uint8),'RGBA')
    # ---- flowers ----
    def tulip(s,x,y,a,L,c1,c2,c3,dot=None):
        for sd in(1,-1):
            p=lambda u,v:(x+math.cos(a)*u-math.sin(a)*v*sd,y+math.sin(a)*u+math.cos(a)*v*sd)
            s.stroke(s.curve(p(0,0),p(L*.12,L*.62),p(L*.72,L*.50),p(L*1.06,L*.34)),L*.40,c1,c2,'leaf')
            s.stroke(s.curve(p(0,0),p(L*.22,L*.26),p(L*.62,L*.24),p(L*.98,L*.05)),L*.28,c3,c2,'leaf')
        for i in range(3): s.dot(x+math.cos(a)*L*(.28+i*.17),y+math.sin(a)*L*(.28+i*.17),L*(.045-.008*i),dot or c3)
    def rose(s,x,y,R,c1,c2,c3,n=7,layers=3):
        for l in range(layers):
            q=R*(1-l*.30);k=max(4,n-l)
            for i in range(k):
                a=i*2*math.pi/k+l*.45;P=[(x+math.cos(a+t)*q*.70,y+math.sin(a+t)*q*.70) for t in np.linspace(-math.pi/k*1.25,math.pi/k*1.25,24)];s.stroke(P,q*.62,mix(c1,c2,.15+l*.1),mix(c2,c3,.25+l*.28),'s')
        s.dot(x,y,R*.17,c3);[s.dot(x+math.cos(i*1.05)*R*.25,y+math.sin(i*1.05)*R*.25,R*.045,c1) for i in range(6)]
    def daisy(s,x,y,R,c1,c2,mid,n=9,a0=0):
        for i in range(n): a=a0+i*2*math.pi/n;s.stroke(s.curve((x+math.cos(a)*R*.16,y+math.sin(a)*R*.16),(x+math.cos(a-.25)*R*.5,y+math.sin(a-.25)*R*.5),(x+math.cos(a)*R*.85,y+math.sin(a)*R*.85),(x+math.cos(a)*R,y+math.sin(a)*R),30),R*.40,c1,c2,'leaf')
        s.dot(x,y,R*.2,mid)
    def spray(s,P,L,W,c1,c2,step=9,out=.8,prof='comma'):
        for i in range(6,len(P)-3,step):
            x0,y0=P[i-1];x1,y1=P[min(len(P)-1,i+1)];a=math.atan2(y1-y0,x1-x0);q=1-.45*i/len(P)
            for sd in(1,-1): e=a+sd*out;s.leaf(x1,y1,e,L*q,W*q*1.15,-sd*.16,c1,c2)
    def leaf(s,x,y,a,L,W,bend,c1=None,c2=None,gold=False,vein=None):
        """a pointed leaf with a gentle bend"""
        ca_,sa=math.cos(a),math.sin(a);p=lambda u,v:(x+ca_*u-sa*v,y+sa*u+ca_*v);b=bend*L
        P=s.curve(p(0,0),p(L*.35,-b*.6),p(L*.72,-b*.2),p(L,b*1.1),30);s.stroke(P,W,c1 or (0,0,0),c2 or (0,0,0),'leaf',gold=gold)
        if vein: s.line(P[3:-5],max(.7,W*.07),vein,.8)
        return P
