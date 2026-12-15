# paints a fifteenth-century style bar-frame border: gold and color bars, curling acanthus, pen scrolls with gold balls
import math,random,numpy as np,cairocffi as ca
from scipy import ndimage as nd
from PIL import Image
BLU=((.11,.17,.33),(.25,.37,.58),(.74,.80,.84));ROS=((.42,.17,.17),(.72,.43,.40),(.94,.82,.76));GRN=((.17,.24,.13),(.40,.48,.28),(.80,.82,.60));ORG=((.46,.24,.10),(.75,.49,.24),(.94,.80,.56))
mix=lambda a,b,t:tuple(x+(y-x)*t for x,y in zip(a,b))
class Pg:
    def __init__(s,w,h,sc):
        s.w,s.h,s.sc=w,h,sc;s.im=ca.ImageSurface(ca.FORMAT_ARGB32,int(w*sc),int(h*sc));s.c=ca.Context(s.im);s.c.scale(sc,sc);s.gold=ca.ImageSurface(ca.FORMAT_A8,int(w*sc),int(h*sc));s.g=ca.Context(s.gold);s.g.scale(sc,sc)
        for c in(s.c,s.g):c.set_line_cap(1);c.set_line_join(1)
    def leaf(s,x,y,a,L,W,turn,pal,pal2=None,lob=6,curl=1.6,tip=.34):
        """a strap of acanthus: scalloped outer edge, smooth inner edge, the end rolling over to show its other side"""
        c=s.c;n=170;P=[];px,py=x,y
        for i in range(n+1):
            t=i/n;P.append((px,py,a,t));k=turn*(.6+curl*3.2*max(0,t-.45)**1.3*2.2);st=L/n*(1-.62*max(0,t-.5)/.5);a+=k*3.1/n;px+=math.cos(a)*st;py+=math.sin(a)*st
        def wid(t): base=math.sin(math.pi*min(1,.10+.9*t)**.75)**.8*(1-.35*t);f=abs(math.sin(math.pi*lob*t**.85));return W*base*(.62+.46*f**.55),W*base*.42,f
        S=-1 if turn>0 else 1;m=18
        def pt(i,v): x,y,a,t=P[i];o,q,f=wid(t);d=S*(v*o if v>0 else v*q);return x-math.sin(a)*d,y+math.cos(a)*d
        for i in range(n):
            t=P[i][3];f=wid(t)[2];pl=pal2 if pal2 and t>1-tip else pal
            for j in range(m):
                v0=-1+2*j/m;v1=-1+2*(j+1)/m;v=(v0+v1)/2
                l=(.50+.42*f-.55*max(0,v)**2.2*(1-f*.3)) if v>0 else .62-.75*(-v)**1.3
                l+=.10*math.sin(v*9+f*2)*.5;l=max(0,min(1,l));col=mix(pl[0],pl[1],l/.55) if l<.55 else mix(pl[1],pl[2],(l-.55)/.45*.75)
                A,B,C,D=pt(i,v0),pt(i,v1),pt(i+1,v1),pt(i+1,v0);c.move_to(*A);c.line_to(*B);c.line_to(*C);c.line_to(*D);c.close_path();c.set_source_rgb(*col);c.fill_preserve();c.set_line_width(.35);c.stroke()
        g=s.g;g.save();g.set_operator(ca.OPERATOR_DEST_OUT);g.move_to(*pt(0,1.04));[g.line_to(*pt(i,1.04)) for i in range(n+1)];[g.line_to(*pt(i,-1.04)) for i in range(n,-1,-1)];g.close_path();g.set_source_rgba(0,0,0,1);g.fill();g.restore()
        # outline, midrib, white brush strokes to each lobe
        for v,wd in((1,.95),(-1,.95)):
            c.move_to(*pt(0,v));[c.line_to(*pt(i,v)) for i in range(n+1)];c.set_source_rgba(.13,.07,.05,.9);c.set_line_width(wd);c.stroke()
        c.move_to(*pt(4,-.1));[c.line_to(*pt(i,-.1)) for i in range(4,n-6)];c.set_source_rgba(*pal[0],.75);c.set_line_width(.8);c.stroke()
        c.move_to(*pt(6,.06));[c.line_to(*pt(i,.06)) for i in range(6,n-20)];c.set_source_rgba(1,1,.97,.8);c.set_line_width(.7);c.stroke()
        for k in range(lob):
            tc=((k+.5)/lob)**(1/.85);i1=int(tc*n)
            for d,e in((0,.86),(-3,.72),(3,.70)):
                i0=max(1,i1-9+d);ie=min(n,max(1,i1+d));c.move_to(*pt(i0,.12));c.curve_to(*pt(i0,.35),*pt(ie,.5),*pt(ie,e));c.set_source_rgba(1,1,.97,.72 if d==0 else .4);c.set_line_width(.85 if d==0 else .5);c.stroke()
        return P[-1]
    def ball(s,x,y,r):
        s.g.new_path();s.g.arc(x,y,r,0,7);s.g.set_source_rgba(0,0,0,1);s.g.fill();s.late=getattr(s,'late',[]);s.late.append((x,y,r))
    def bar(s,x0,y0,x1,y1,w=7.5):
        g=s.g;g.move_to(x0,y0);g.line_to(x1,y1);g.set_line_width(w);g.set_line_cap(0);g.set_source_rgba(0,0,0,1);g.stroke();g.set_line_cap(1);c=s.c;dx,dy=x1-x0,y1-y0;l=math.hypot(dx,dy);nx,ny=-dy/l,dx/l;seg=max(2,round(l/150))
        for i in range(seg):
            a,b=i/seg,(i+1)/seg;pal=(BLU,ROS)[i%2]
            for sd in(1,):
                o=sd*(w/2+3.1);c.set_line_cap(0);c.move_to(x0+dx*a+nx*o,y0+dy*a+ny*o);c.line_to(x0+dx*b+nx*o,y0+dy*b+ny*o);c.set_source_rgb(*pal[1]);c.set_line_width(5.6);c.stroke();c.move_to(x0+dx*a+nx*(o+1.7),y0+dy*a+ny*(o+1.7));c.line_to(x0+dx*b+nx*(o+1.7),y0+dy*b+ny*(o+1.7));c.set_source_rgba(*pal[0],.8);c.set_line_width(1.6);c.stroke();c.set_line_cap(1)
                k=0;d=l*a+5
                while d<l*b-4:
                    q=d/l;X,Y=x0+dx*q+nx*(o-.3),y0+dy*q+ny*(o-.3);c.new_path();c.arc(X,Y,.85 if k%3 else 1.25,0,7);c.set_source_rgba(1,1,.96,.85);c.fill();d+=5.2;k+=1
        for o in(-w/2,w/2,w/2+6): c.move_to(x0+nx*o,y0+ny*o);c.line_to(x1+nx*o,y1+ny*o);c.set_source_rgba(.12,.06,.04,.92);c.set_line_width(.9);c.stroke()
    def pen(s,x,y,a,L,turn,occ,r,depth=0):
        """brown-ink hairline that curls up on itself, with leaves, buds and gold balls; keeps off what is already painted"""
        if L<14:return
        n=int(L/1.5);pts=[(x,y)];k0=turn*1.5/ (L*.23);K=k0*.35;out=[]
        for i in range(n):
            t=i/n;a+=K*(1+5.0*t*t);x+=math.cos(a)*1.5;y+=math.sin(a)*1.5
            ix,iy=int(x*s.q),int(y*s.q)
            if not(0<=iy<occ.shape[0] and 0<=ix<occ.shape[1]) or occ[iy,ix]: break
            pts.append((x,y));out.append((x,y,a,t))
        if len(out)<8:return
        c=s.c;c.move_to(*pts[0]);[c.line_to(*p) for p in pts[1:]];c.set_source_rgba(.24,.14,.07,.88);c.set_line_width(.75);c.stroke()
        for x1,y1,_,_ in out[::2]: occ[max(0,int((y1-2.4)*s.q)):int((y1+2.4)*s.q)+1,max(0,int((x1-2.4)*s.q)):int((x1+2.4)*s.q)+1]|=0
        for i in range(5,len(out)-2,7):
            x1,y1,b,t=out[i];sd=1 if (i//7)%2 else -1;b2=b+sd*1.05;l=r.uniform(4.5,7.5);ex,ey=x1+math.cos(b2)*l,y1+math.sin(b2)*l
            c.move_to(x1,y1);c.curve_to(x1+math.cos(b)*l*.5,y1+math.sin(b)*l*.5,ex,ey,ex,ey);c.set_source_rgba(.24,.14,.07,.85);c.set_line_width(.6);c.stroke();q=r.random()
            if q<.40:s.ball(ex,ey,r.uniform(1.5,2.4));[(c.move_to(ex+math.cos(z)*2.4,ey+math.sin(z)*2.4),c.line_to(ex+math.cos(z)*4.4,ey+math.sin(z)*4.4)) for z in np.arange(0,6.28,.9)];c.set_source_rgba(.24,.14,.07,.8);c.set_line_width(.4);c.stroke()
            elif q<.80:
                pal=GRN
                for z in(-.6,.6): c.move_to(ex,ey);c.curve_to(ex+math.cos(b2+z)*4,ey+math.sin(b2+z)*4,ex+math.cos(b2+z*.3)*7,ey+math.sin(b2+z*.3)*7,ex+math.cos(b2)*7.5,ey+math.sin(b2)*7.5);c.curve_to(ex+math.cos(b2)*4,ey+math.sin(b2)*4,ex,ey,ex,ey);c.set_source_rgb(*mix(pal[0],pal[1],.75 if z>0 else 1.2 if 0 else .45));c.fill()
            else:
                pal=r.choice((BLU,ROS,ORG))
                for z in range(5): w=z*1.2566+b2;c.new_path();c.arc(ex+math.cos(w)*2.1,ey+math.sin(w)*2.1,1.6,0,7);c.set_source_rgb(*mix(pal[1],pal[2],.25));c.fill_preserve();c.set_source_rgba(*pal[0],.9);c.set_line_width(.35);c.stroke()
                s.ball(ex,ey,1.2)
        x1,y1,b,t=out[-1];s.ball(x1,y1,2.6)
        if depth<3:
            for f in(.28,.55):
                i=int(len(out)*f);x1,y1,b,t=out[i];s.pen(x1,y1,b-turn*.9,L*.66,-turn,occ,r,depth+1)
    def finish(s,seed=2):
        c=s.c;r=random.Random(seed)
        for x,y,q in getattr(s,'late',[]): c.new_path();c.arc(x,y,q,0,7);c.set_source_rgba(.16,.08,.03,.9);c.set_line_width(.5);c.stroke()
        s.im.flush();s.gold.flush();H,W=s.im.get_height(),s.im.get_width();A=np.frombuffer(s.im.get_data(),np.uint8).reshape(H,s.im.get_stride()//4,4)[:,:W].astype(np.float32)/255;A=A[...,[2,1,0,3]].copy();G=np.frombuffer(s.gold.get_data(),np.uint8).reshape(H,s.gold.get_stride())[:,:W].astype(np.float32)/255
        rg=np.random.default_rng(seed);n=lambda q:(lambda z:z/z.std())(nd.gaussian_filter(rg.normal(size=(H,W)),q))
        # pigment: granular, thinner in places
        pig=1+.04*n(.8)+.06*n(4)+.06*n(22);rgb=np.clip(A[...,:3]/np.maximum(A[...,3:],1e-3)*pig[...,None],0,1);al=A[...,3]*np.clip(1-.05*np.clip(n(2.2)-.9,0,3),.5,1)
        # burnished gold on raised gesso: lit relief, soft reflections, worn spots showing red clay
        m=G>.4;d=nd.distance_transform_edt(m);hgt=np.sqrt(np.clip(1-(1-np.clip(d/(2.6*s.sc),0,1))**2,0,1))*2.4*s.sc+n(2.5)*.09*s.sc+n(11)*.45*s.sc;gy,gx=np.gradient(nd.gaussian_filter(hgt,.7));nz=1/np.sqrt(1+gx**2+gy**2);nx,ny=-gx*nz,-gy*nz;df=np.clip(-.5*nx-.6*ny+.62*nz,0,1);ref=np.clip(.5+.9*ny*-1-.35*nx+.16*n(30),0,1);sp=np.clip(-.42*nx-.5*ny+.76*nz,0,1)**26
        g=np.stack([.56+.42*ref,.38+.44*ref,.12+.30*ref],-1)*(.66+.48*df)[...,None]+sp[...,None]*np.array([.5,.46,.32]);wear=np.clip(n(1.6)-2.1,0,1)[...,None];g=g*(1-wear)+wear*np.array([.52,.2,.1]);g=np.clip(g,0,1)
        sh=np.roll(np.roll(nd.gaussian_filter(G,1.0*s.sc),int(1.0*s.sc),0),int(.7*s.sc),1)*.22*(1-G)
        a2=al+sh*(1-al);rgb=(rgb*al[...,None]+np.array([.15,.08,.03])*(sh*(1-al))[...,None])/np.maximum(a2,1e-4)[...,None]
        lin=nd.gaussian_filter(G,.45);on=(A[...,3]>.6)&(A[...,:3].sum(-1)<.75*A[...,3]*3*.32);lin=np.where(on,0,lin)
        O=np.dstack([rgb*(1-lin[...,None])+g*lin[...,None],a2+lin*(1-a2)]);return Image.fromarray((np.clip(O,0,1)*255).astype(np.uint8),'RGBA')
def border(W,H,mode,sc=1.56,seed=4,M=(96,92,92,100)):
    """mode 'full' frames the page; 'side' is one bar with sprays for text pages. M: left,top,right,bottom margin of the bar"""
    p=Pg(W,H,sc);r=random.Random(seed);p.q=1.;L,T,R,B=M[0],M[1],W-M[2],H-M[3];sprays=[]
    def spray(X,Y,a,size,c1,c2,c3,flip=1,sp=1.32):
        """a knot of long leaves that trail away along the bar in both directions"""
        for sd in(1,-1):
            k=1 if sd==flip else .72
            p.leaf(X,Y,a+sd*sp,size*(1.75 if sp<2 else 2.2)*k,size*.20,-sd*(.62 if sp<2 else .34),c1 if sd==flip else c2,c2 if sd==flip else c3,9,2.1,.3)
            p.leaf(X,Y,a+sd*(.62 if sp<2 else .85),size*(.92 if sp<2 else 1.15)*k,size*.165,-sd*.95,c3 if sd==flip else c1,c1 if sd==flip else c2,6,1.7,.36)
        p.leaf(X,Y,a+.15*flip,size*.46,size*.12,.9*flip,c2,c3,4)
        p.ball(X+math.cos(a)*1.5,Y+math.sin(a)*1.5,size*.045)
    def rin(x0,y0,x1,y1,half):
        """running scroll: one wandering stem with a coil in every bend"""
        c=p.c;dx,dy=x1-x0,y1-y0;l=math.hypot(dx,dy);ux,uy=dx/l,dy/l;nx,ny=-uy,ux;k=max(2,round(l/(half*1.34)));lam=l/k;A=half*.80
        at=lambda t:(x0+ux*t*l+nx*A*math.sin(math.pi*k*t)*(.96+.08*math.sin(t*37)),y0+uy*t*l+ny*A*math.sin(math.pi*k*t)*(.96+.08*math.sin(t*37)))
        def hair(Q,w0=.95,w1=.45):
            m=len(Q)
            for i in range(m-1): c.move_to(*Q[i]);c.line_to(*Q[i+1]);c.set_line_width(w0+(w1-w0)*i/m);c.set_source_rgba(.25,.15,.08,.92);c.stroke()
        def ok(x,y,q=0):
            ix,iy=int(x),int(y);return 0<=iy<occ.shape[0] and 0<=ix<occ.shape[1] and not occ[iy,ix]
        run=[]
        for i in range(int(l/1.2)+1):
            q=at(i*1.2/l)
            if ok(*q): run.append(q)
            else:
                if len(run)>3: hair(run,.9,.9)
                run=[]
        if len(run)>3: hair(run,.9,.9)
        for b in range(k):
            s0=1 if b%2==0 else -1;cx=x0+ux*(b+.5)*lam-nx*s0*A*.10;cy=y0+uy*(b+.5)*lam-ny*s0*A*.10;rad=min(lam*.56,half*.86)*r.uniform(.9,1.08);turns=r.uniform(2.2,2.7);Q=[];n=90;d=-s0;a0=math.atan2(-uy*lam/2+ny*s0*A*.1,-ux*lam/2+nx*s0*A*.1)
            for i in range(n+1):
                t=i/n;q=rad*(1-t)**.72*(1-.06*math.sin(t*9));th=a0+d*turns*2*math.pi*t*.62;Q.append((cx+math.cos(th)*q,cy+math.sin(th)*q,th+d*math.pi/2))
            Q=[q for q in Q if ok(q[0],q[1])]
            if len(Q)<20: continue
            hair([q[:2] for q in Q]);z=0
            for i in range(3,len(Q)-4,3):
                x,y,h=Q[i];z+=1
                for sd in((1,-1) if z%3 else (-1,)):
                    f=1-.55*i/len(Q);h2=h+sd*.85*d;L0=half*.155*f*r.uniform(.85,1.2);ex,ey=x+math.cos(h2)*L0,y+math.sin(h2)*L0
                    if not ok(ex,ey): continue
                    c.move_to(x,y);c.curve_to(x+math.cos(h)*L0*.6,y+math.sin(h)*L0*.6,ex-math.cos(h2)*L0*.3,ey-math.sin(h2)*L0*.3,ex,ey);c.set_source_rgba(.25,.15,.08,.88);c.set_line_width(.5);c.stroke();q=r.random()
                    if q<.36: p.ball(ex,ey,1.75*f+.45);c.move_to(ex,ey);c.line_to(ex+math.cos(h2)*(3.6*f+1.2),ey+math.sin(h2)*(3.6*f+1.2));c.set_line_width(.45);c.set_source_rgba(.25,.15,.08,.85);c.stroke()
                    else: lf(ex,ey,h2,6.6*f+1.4,GRN)
            x,y,h=Q[-1];pl=r.choice((ROS,BLU,ORG))
            if r.random()<.42 and rad>12:
                for z in range(6): w0=z*1.0472;lf(x+math.cos(w0)*1.2,y+math.sin(w0)*1.2,w0,rad*.21+1.6,pl,1)
                p.ball(x,y,1.9)
            else: p.ball(x,y,2.5);[lf(x+math.cos(w0)*2.6,y+math.sin(w0)*2.6,w0,4.2,GRN) for w0 in(h-.9,h,h+.9)]
        # loose gold and green seeds in what is left
    def lf(x,y,a,l,pl,fat=0):
        c=p.c;w=.62 if fat else .42
        for z in(-w,w): c.move_to(x,y);c.curve_to(x+math.cos(a+z*1.5)*l*.42,y+math.sin(a+z*1.5)*l*.42,x+math.cos(a+z*.6)*l*.85,y+math.sin(a+z*.6)*l*.85,x+math.cos(a)*l,y+math.sin(a)*l);c.close_path();c.set_source_rgb(*mix(pl[0],pl[1],.35 if z>0 else 1));c.fill()
        c.move_to(x,y);c.line_to(x+math.cos(a)*l*.8,y+math.sin(a)*l*.8);c.set_source_rgba(*pl[2],.55);c.set_line_width(.35);c.stroke()
    if mode=='full':
        p.bar(R,T,L,T);p.bar(L,T,L,B);p.bar(L,B,R,B);p.bar(R,B,R,T);S0=min(M)*.98
        spray(L,T,math.pi*1.25,S0*1.12,BLU,ROS,GRN,1,2.22);spray(R,B,math.pi*.25,S0*1.12,ROS,BLU,ORG,1,2.22)
        spray(R,T,-math.pi*.25,S0*1.02,ROS,BLU,ORG,-1,2.22);spray(L,B,math.pi*.75,S0*1.02,BLU,ROS,GRN,-1,2.22)
        # uneven spacing, as a painter would place them
        spray(L+(R-L)*.44,T,-math.pi/2,S0*.9,ORG,BLU,ROS);spray(L+(R-L)*.57,B,math.pi/2,S0*.9,GRN,ROS,BLU,-1)
        spray(L,T+(B-T)*.55,math.pi,S0*.84,ROS,GRN,BLU,-1);spray(R,T+(B-T)*.46,0,S0*.84,BLU,ORG,ROS)
    else:
        p.bar(L,H-64,L,64);S0=L*.9
        p.leaf(L-1,84,-math.pi/2-.1,74,13,-.5,BLU,ROS,9,2.1,.3);p.leaf(L+2,74,-math.pi/2-.75,84,13,-1.0,ROS,ORG,6);p.leaf(L-1,H-84,math.pi/2+.1,74,13,.5,ROS,BLU,9,2.1,.3);p.leaf(L+2,H-74,math.pi/2+.75,84,13,1.0,GRN,ROS,6)
        for f,q in((.36,(ROS,BLU,GRN,1)),(.68,(BLU,ORG,ROS,-1))): spray(L,H*f,math.pi,S0*.95,*q)
    p.im.flush();p.gold.flush();A=np.frombuffer(p.im.get_data(),np.uint8).reshape(p.im.get_height(),-1,4)[...,3];A=np.maximum(A,np.frombuffer(p.gold.get_data(),np.uint8).reshape(p.im.get_height(),-1)[:,:A.shape[1]])
    occ=nd.zoom((A[:,:int(W*sc)]>30).astype(np.float32),1/sc,order=0)>.5;h,w=occ.shape;occ=nd.binary_dilation(occ,iterations=2);occ[:20]=occ[-20:]=1;occ[:,:18]=1
    if mode=='full':
        occ[:,-18:]=1;e=20;hL=(L-e-6)/2;hT=(T-e-6)/2;hR=(W-R-e-6)/2;hB=(H-B-e-6)/2
        rin(L-20,e+hT,R+20,e+hT,hT);rin(R+20,H-e-hB,L-20,H-e-hB,hB);rin(e+hL,B+10,e+hL,T-10,hL);rin(W-e-hR,T-10,W-e-hR,B+10,hR)
    else: hL=(L-24)/2;rin(18+hL,H-24,18+hL,24,hL)
    return p.finish(seed)
if __name__=='__main__':
    import sys
    f=border(1080,840,'full');s=border(104,840,'side',M=(84,0,0,0));W=Image.new('RGB',(f.width+s.width+30,f.height),(238,226,198));W.paste(f,(0,0),f);W.paste(s,(f.width+30,0),s);W.save('/tmp/ill.png')
