# whole covers modeled as relief and rendered: metalwork shrine (Iona), enamel plaque (High Middle Ages), carved oak (Viking)
import sys,math,numpy as np
from scipy import ndimage as nd
import cairocffi as ca
from rend import scene,mesh,catcher
import bpy
Q=1.25
def cav(f,W,H):
    w,h=int(W*Q),int(H*Q);s=ca.ImageSurface(ca.FORMAT_A8,w,h);c=ca.Context(s);c.scale(Q,Q);c.set_line_cap(1);c.set_line_join(1);f(c);s.flush();return np.frombuffer(s.get_data(),np.uint8).reshape(h,s.get_stride())[:,:w].astype(np.float32)/255
def plait(X,Y,x0,y0,L,W,n,rib=.30,vert=False):
    """woven band: n strands bouncing between the edges, passing over and under in turn"""
    if vert: X,Y,x0,y0=Y,X,y0,x0
    x=X-x0;y=Y-y0;inn=(x>=0)&(x<=L)&(y>=0)&(y<=W);g=W/n;P=2*W*max(1,round(n/2))/max(1,round(n/2))*1.06;P=L/max(1,round(L/(2*W*.95)));z=np.full(X.shape,-9.,np.float32);e=np.clip(np.minimum(y,W-y)/(g*.6),0,1);m=g*.46
    for j in range(n):
        u=((x-j*P/n)/P)%1;tri=1-np.abs(2*u-1);t=.5-.5*np.cos(math.pi*tri);t=.82*tri+.18*t;yy=m+(W-2*m)*t;sl=2*(W-2*m)/P;d=np.abs(y-yy)/math.hypot(1,sl);up=u<.5;o=np.cos(math.pi*(yy-0)/g)*np.where(up,1,-1)*e;r=g*rib;prof=np.sqrt(np.clip(1-(d/r)**2,0,1))**.7;ln=.16*np.exp(-((d/r-.0)/.16)**2);z=np.maximum(z,np.where(d<r,(prof-ln)*.62+.42*o,-9))
    return np.where(inn&(z>-5),z*g*.30+g*.32,0)*(inn),inn
def spir(X,Y,cx,cy,R,s=1):
    r=np.hypot(X-cx,Y-cy);a=np.arctan2(Y-cy,X-cx);o=np.zeros_like(X)
    for k in range(3):
        q=((r/R*.92-s*a/(2*math.pi)+k/3)%1);o=np.maximum(o,np.sqrt(np.clip(1-((q-.5)/.40)**2,0,1)))
    return np.where(r<R,o,0),r<R
def rect(X,Y,x,y,w,h,b): return np.clip(np.minimum(np.minimum(X-x,x+w-X),np.minimum(Y-y,y+h-Y))/b,0,1)
bev=lambda t:np.sqrt(np.clip(1-(1-t)**2,0,1))
def board(name,h,col,met,ro,H,samples=44):
    W=1080;ny,nx=h.shape;s=scene(nx,ny,W/100,H/100,samples);Y,X=np.mgrid[0:ny,0:nx];me=mesh(s,(X/Q-W/2)/100,-(Y/Q-H/2)/100,h/100,np.ones_like(h,bool),{'r':col[...,0],'g':col[...,1],'b':col[...,2],'m':met,'q':ro},bpy.data.materials.new('b'));m=me.data.materials[0];m.use_nodes=True;nt=m.node_tree;b=nt.nodes['Principled BSDF'];N=nt.nodes.new;A=lambda k:(lambda a:(setattr(a,'attribute_name',k),a.outputs['Fac'])[1])(N('ShaderNodeAttribute'));cc=N('ShaderNodeCombineColor');[nt.links.new(A(k),cc.inputs[i]) for i,k in enumerate('rgb')];nt.links.new(cc.outputs[0],b.inputs['Base Color']);nt.links.new(A('m'),b.inputs['Metallic']);nt.links.new(A('q'),b.inputs['Roughness'])
    n3=N('ShaderNodeTexNoise');n3.inputs['Scale'].default_value=1.4;n3.inputs['Detail'].default_value=6;tc=N('ShaderNodeTexCoord');nt.links.new(tc.outputs['Object'],n3.inputs['Vector']);bp=N('ShaderNodeBump');bp.inputs['Strength'].default_value=.3;bp.inputs['Distance'].default_value=.06;nt.links.new(n3.outputs[0],bp.inputs['Height']);nt.links.new(bp.outputs[0],b.inputs['Normal'])
    for o in s.objects:
        if o.type=='LIGHT': o.location*=1.5;o.data.energy*=2.7;o.data.size*=1.6
    s.render.film_transparent=False;s.render.image_settings.color_mode='RGB';s.render.filepath=f'out/b-{name}.png';bpy.ops.render.render(write_still=True)
def noise(shape,seed,*s): r=np.random.default_rng(seed).normal(size=shape);z=nd.gaussian_filter(r,s if len(s)>1 else s[0]);return z/z.std()
def patina(h,col,k=1.,dark=(.05,.028,.012),a=7):
    c=np.clip((nd.gaussian_filter(h,a)-h)*.16*k+.10*noise(h.shape,3,9)+.08*noise(h.shape,4,40),0,1)[...,None];return col*(1-c)+np.array(dark)*c,c[...,0]
GOLD=np.array([.88,.58,.23]);SILV=np.array([.72,.69,.64]);GEM=[np.array([.40,.006,.02]),np.array([.008,.05,.34]),np.array([.008,.20,.06]),np.array([.55,.22,.02])]
def gemset(X,Y,L,h,col,met,ro):
    for i,(x,y,r,k) in enumerate(L):
        sl=(slice(max(0,int((y-r*1.9)*Q)),int((y+r*1.9)*Q)),slice(max(0,int((x-r*1.9)*Q)),int((x+r*1.9)*Q)));xx,yy=X[sl],Y[sl];d=np.hypot(xx-x,yy-y);a=np.arctan2(yy-y,xx-x);hh=h[sl];b0=hh.max()*.6
        nb=max(14,int(r*1.1));bead=np.zeros_like(d);ang=np.round(a/(2*math.pi/nb))*(2*math.pi/nb);bd=np.hypot(xx-x-r*1.42*np.cos(ang),yy-y-r*1.42*np.sin(ang));br=r*1.42*math.pi/nb*.95;bead=np.where(bd<br,b0+br*1.2*np.sqrt(np.clip(1-(bd/br)**2,0,1)),0);col_=np.where((d<r*1.28)&(d>r*.96),b0+r*.55*np.sqrt(np.clip(1-((d-r*1.12)/(r*.16))**2,0,1)),0);pl=np.where(d<r*1.62,b0*.9,0);g=d<r
        hn=np.maximum.reduce([hh,bead,col_,pl]);hn=np.where(g,b0+r*.80*np.sqrt(np.clip(1-(d/r)**2,0,1)),hn);ch=(hn>hh)|g;h[sl]=hn;col[sl]=np.where(g[...,None],GEM[k],np.where(ch[...,None],GOLD*np.where(d<r*1.02,.35,1)[...,None],col[sl]));met[sl]=np.where(g,0,np.where(ch,1,met[sl]));ro[sl]=np.where(g,.07,np.where(ch,.22,ro[sl]))
def grid(H): Y,X=np.mgrid[0:int(H*Q),0:int(1080*Q)].astype(np.float32);return X/Q,Y/Q
def iona(H):
    X,Y=grid(H);h=np.zeros_like(X);W=1080;col=np.ones(X.shape+(3,),np.float32)*SILV
    def add(z): 
        nonlocal h;h=np.maximum(h,z)
    h+=3+rect(X,Y,0,0,W,H,10)*0
    fr=62;g=26;hh=h
    for a in((g,g,W-2*g,fr,0),(g,H-g-fr,W-2*g,fr,0),(g,g+fr,fr,H-2*g-2*fr,1),(W-g-fr,g+fr,fr,H-2*g-2*fr,1)):
        x,y,w,k,v=a;z,i=plait(X,Y,x+9,y+9,(k if v else w)-18,fr-18,4,.30,bool(v));b=rect(X,Y,x,y,w,k,4);ed=np.minimum(np.minimum(X-x,x+w-X),np.minimum(Y-y,y+k-Y));rim=np.where((ed>0)&(ed<8),9*np.sqrt(np.clip(1-((ed-4)/4)**2,0,1)),0);add(3+rim);add(np.where(i,2+z*1.15,0))
    # cross with interlace arms, wide-armed, under a ring
    cx,cy=W/2,(H-150)/2+0;ch=(H-150-2*(g+fr)-24)/2;cw=min((W-2*(g+fr)-40)/2,ch*1.55);t=78
    parts=[(cx-t/2,cy-ch,t,2*ch,1),(cx-cw,cy-t/2,2*cw,t,0)]
    R=min(ch,cw)*.60;rr=np.hypot(X-cx,Y-cy);ring=np.abs(rr-R)<19;add(np.where(ring,12*bev(np.clip((19-np.abs(rr-R))/5,0,1)),0));ang=(np.arctan2(Y-cy,X-cx)/(2*math.pi)*34)%1;add(np.where(np.abs(rr-R)<10,12+4*np.sqrt(np.clip(1-((ang-.5)/.42)**2-((rr-R)/10)**2,0,1)),0))
    for x,y,w,k,v in parts:
        b=rect(X,Y,x,y,w,k,5);h=np.where(b>0,0,h);add(16*bev(b));ed=np.minimum(np.minimum(X-x,x+w-X),np.minimum(Y-y,y+k-Y));inn=ed>9;h=np.where(inn,9,h)
    for x,y,w,k,v in parts:
        z,i=plait(X,Y,x+9,y+9,(k if v else w)-18,t-18,4,.30,bool(v));c=(np.abs(X-cx)<t/2)&(np.abs(Y-cy)<t/2);h=np.where(i&~c,np.maximum(h,9+z*1.15),h)
    b=rr<t*.78;h=np.where(b,18*bev(np.clip((t*.78-rr)/6,0,1)),h)
    # spiral roundels in the quarters
    qx,qy=(cw+R*.6)/2+30,ch*.60;S=[]
    for sx in(-1,1):
        for sy in(-1,1):
            rad=min(96,ch*.36);x0,y0=cx+sx*min(max(R+150,cw*.62),W/2-g-fr-rad-22),cy+sy*ch*.66;z,i=spir(X,Y,x0,y0,rad,sx*sy);d=np.hypot(X-x0,Y-y0);add(np.where(i,3+9*z*np.clip((rad-d)/8,0,1),0));add(np.where(np.abs(d-rad-5)<6,11*np.sqrt(np.clip(1-((d-rad-5)/6)**2,0,1))+3,0));S.append((x0,y0))
    # smooth plaque for the title
    p=rect(X,Y,230,H-232,620,140,5);h=np.where(p>0,14*bev(p),h);ed=np.minimum(np.minimum(X-230,850-X),np.minimum(Y-H+232,H-92-Y));h=np.where((ed>7)&(ed<12),11.5,h)
    plain=(h<3.5);h+=plain*(noise(h.shape,8,7)*.22+noise(h.shape,18,3)*.05);gilt=(h>8.5);col=np.where(gilt[...,None],GOLD,SILV*.8);col,c=patina(h,col,1.15);met=np.ones_like(h);ro=.24+.4*c+.12*plain
    G=[(cx,cy,40,0)]+[(x,y,15,3) for x,y in S]+[(cx,cy-ch+t/2,17,2),(cx,cy+ch-t/2,17,2),(cx-cw+t/2,cy,17,1),(cx+cw-t/2,cy,17,1)]+[(g+fr/2,g+fr/2,19,0),(W-g-fr/2,g+fr/2,19,1),(g+fr/2,H-g-fr/2,19,1),(W-g-fr/2,H-g-fr/2,19,0)]
    h=h.copy();gemset(X,Y,G,h,col,met,ro);return nd.gaussian_filter(h,.7),col,met,ro
def high(H):
    X,Y=grid(H);W=1080;h=np.full(X.shape,6.,np.float32);col=np.ones(X.shape+(3,),np.float32)*GOLD;met=np.ones_like(h);ro=np.full(h.shape,.24,np.float32);fr=92
    inner=rect(X,Y,fr+14,fr+14,W-2*fr-28,H-2*fr-28,1)>0;cx,cy=W/2,(H-110)/2;mh=min(262,(cy-122)/1.1);mw=mh*.70;e=((X-cx)/mw)**2+((Y-cy)/mh)**2
    rng=np.random.default_rng(12);bots=[]
    def lines(c):   # gold left standing between the enamel: running vines and flowers
        c.set_line_width(4.6)
        step=132;cols=int((W-2*fr-40)//step);rows=int((H-2*fr-40)//step);ox=(W-cols*step)/2;oy=(H-rows*step)/2
        for i in range(cols):
            for k in range(rows):
                x,y=ox+(i+.5)*step,oy+(k+.5)*step;d=1 if (i+k)%2 else -1;c.save();c.translate(x,y);c.rotate((i*7+k*3)%4*math.pi/2)
                px=[]
                for q in range(61): t=q/60;r=55*(1-t)**.8+5;a=d*t*8.2;px.append((math.cos(a)*r,math.sin(a)*r))
                c.move_to(*px[0]);[c.line_to(*z) for z in px];c.stroke()
                for q in(6,16,27): xx,yy=px[q];a=math.atan2(yy,xx);c.save();c.translate(xx,yy);c.rotate(a+d*.5);c.move_to(0,0);c.curve_to(9,-9,20,-7,24,0);c.curve_to(20,7,9,9,0,0);c.fill();c.restore()
                c.new_path()
                for q in range(6): c.save();c.rotate(q*math.pi/3);c.arc(9,0,5,0,7);c.fill();c.restore()
                c.restore();bots.append((x,y))
    g=cav(lines,W,H)>.5;en=inner&~g&(e>1.22)
    B0=np.array([.010,.035,.26]);T=np.array([.02,.20,.30]);WH=np.array([.62,.66,.58]);GR=np.array([.02,.17,.07]);RD=np.array([.33,.012,.015])
    d=nd.distance_transform_edt(en)/Q;col[en]=B0;m=en&(d<5);col[m]=T;m=en&(d<2.4);col[m]=WH*.8
    # mandorla: bands of enamel round a gilt field with the family letter space
    for lo,hi,cc in((1.10,1.20,WH),(1.0,1.09,T),(.90,.99,GR),(.80,.89,RD)): m=(e>lo)&(e<hi);col[m]=cc;en|=m
    h[en]=4.4;met[en]=0;ro[en]=.10;f=e<.79;h[f]=7.5
    # four enamel roundels
    for sx in(-1,1):
        for sy in(-1,1):
            x0,y0=cx+sx*300,cy+sy*(min(mh,H/2-190)*.72);r=np.hypot(X-x0,Y-y0);a=np.arctan2(Y-y0,X-x0);q=r<74;h[q]=9;col[q]=GOLD;met[q]=1;ro[q]=.24
            for lo,hi,cc in((54,67,B0),(16,50,GR)): m=(r>lo)&(r<hi)&~((lo==16)&(np.abs(np.cos(3*a))*36<r-10)&(r>20)&(np.abs(np.cos(3*a))<.25));col[m]=cc;h[m]=7.6;met[m]=0;ro[m]=.1
            m=(r>18)&(r<46)&(np.abs(np.cos(3*a))>.80);col[m]=RD
            m=(r>18)&(r<46)&(np.abs(np.abs(np.cos(3*a))-.78)<.04);col[m]=GOLD;h[m]=9;met[m]=1
    ed=np.minimum(np.minimum(X,W-X),np.minimum(Y,H-Y));h=np.where(ed<fr,11,h);rim=np.exp(-((ed-fr)/4.5)**2)+np.exp(-((ed-20)/4)**2);h+=7*rim
    def en2(c):
        c.set_line_width(2.6);
        for L,f in((W,lambda t:(t,56)),(W,lambda t:(t,H-56)),(H,lambda t:(56,t)),(H,lambda t:(W-56,t))):
            n=int(L/34)
            for i in range(n):
                x,y=f((i+.5)*L/n);v=f(0)[0]!=0;c.save();c.translate(x,y)
                if v: c.rotate(math.pi/2)
                for s in(1,-1): c.move_to(-17,0);c.curve_to(-8,s*22,10,s*22,12,s*9);c.curve_to(12,s*2,3,s*3,4,s*9);c.stroke()
                c.restore()
    ev=cav(en2,W,H);h-=np.where(ed<fr-7,ev*2.6,0)
    p=rect(X,Y,230,H-232,620,124,4);q=p>0;h=np.where(q,13*bev(p),h);col[q]=GOLD;met[q]=1;ro[q]=.24;e2=np.minimum(np.minimum(X-230,850-X),np.minimum(Y-H+232,H-108-Y));h=np.where((e2>7)&(e2<11),11,h)
    h+=np.where(en,noise(h.shape,6,14)*.12,0);c2,c=patina(h,col,1.0);col=np.where(en[...,None],col*(1+.10*noise(h.shape,9,7))[...,None].clip(.7,1.3),c2);ro=np.where(en,ro,ro+.35*c)
    pit=en&(noise(h.shape,21,1.1)>3.1);h[pit]-=.8;col[pit]*=.3
    nx=9;G=[];ny=max(5,round((H-112)/121))
    for i in range(nx): x=56+i*(W-112)/(nx-1);G+=[(x,56,21 if i%2==0 else 14,i%3),(x,H-56,21 if i%2==0 else 14,(i+1)%3)]
    for i in range(1,ny-1): y=56+i*(H-112)/(ny-1);G+=[(56,y,21 if i%2==0 else 14,(i+2)%3),(W-56,y,21 if i%2==0 else 14,i%3)]
    h=h.copy();col=np.clip(col,0,1);gemset(X,Y,G,h,col,met,ro);return nd.gaussian_filter(h,.6),col,met,ro
def viking(H):
    X,Y=grid(H);W=1080;sh=X.shape;rng=np.random.default_rng(7)
    yy=Y+18*nd.gaussian_filter(rng.normal(size=sh),(50,170))*40;rg=np.sin(yy*.34+6*np.sin(yy*.021));gr=nd.gaussian_filter(rng.normal(size=sh),(1.0,60));gr/=gr.std();gr2=nd.gaussian_filter(rng.normal(size=sh),(2.6,140));gr2/=gr2.std()
    t=np.clip(.5+.16*rg+.17*gr+.14*gr2,0,1)[...,None];col=np.array([.060,.027,.011])*(1-t)+np.array([.27,.135,.055])*t;h=16+.55*gr+.5*gr2+.35*rg
    fr=96;g=30
    for x,y,w,k,v in((g,g,W-2*g,fr,0),(g,H-g-fr,W-2*g,fr,0),(g,g+fr,fr,H-2*g-2*fr,1),(W-g-fr,g+fr,fr,H-2*g-2*fr,1)):
        z,i=plait(X,Y,x+10,y+10,(k if v else w)-20,fr-20,4,.33,bool(v));ed=np.minimum(np.minimum(X-x,x+w-X),np.minimum(Y-y,y+k-Y));sunk=(ed>7);h=np.where(sunk,6+z*1.25+.5*gr+.3*rg,h)
    # two facing beasts round the panel: long looping ribbons with pointed heads
    def beast(c):
        for s in(1,-1):
            c.save();c.translate(W/2,H/2);c.scale(s,1)
            c.restore()
    px,py,pw,ph=250,H/2-118,580,236;ed=np.minimum(np.minimum(X-px,px+pw-X),np.minimum(Y-py,py+ph-Y));h=np.where((ed>-12)&(ed<0),h-7*np.sqrt(np.clip(1-((ed+6)/6)**2,0,1)),h)
    met=np.zeros(sh,np.float32);ro=np.full(sh,.52,np.float32)
    c=np.clip((nd.gaussian_filter(h,7)-h)*.13+.06*noise(sh,2,20),0,1)[...,None];hi=np.clip((h-nd.gaussian_filter(h,7))*.05,0,.4)[...,None];col=col*(1-.85*c);col=col*(1-hi)+np.array([.36,.20,.09])*hi
    for yc in(H*.285,H*.715):
        wb=nd.gaussian_filter1d(rng.normal(size=(2,sh[1])),50,axis=1)*22;d=np.minimum(Y-(yc-25)-wb[0],(yc+25)+wb[1]-Y);m=d>0;hm=nd.gaussian_filter(rng.normal(size=sh),(10,13));hm/=hm.std();hs=23+6*bev(np.clip(d/5,0,1))+hm*.9
        for x in(52,200,W/2,W-200,W-52):
            q=np.hypot(X-x,(Y-yc));hs=np.where(q<17,np.maximum(hs,28+12*np.clip(1-(q/17)**2,0,1)**.6),hs)
        h=np.where(m,hs,h);rust=np.clip(.35+.3*noise(sh,15,6)+.2*noise(sh,16,1.5),0,1)[...,None];ic=np.array([.085,.078,.073])*(1-rust*.6)+np.array([.10,.042,.018])*rust*.6;col=np.where(m[...,None],ic,col);met=np.where(m,.85-.5*rust[...,0],met);ro=np.where(m,.40+.22*rust[...,0],ro)
    return nd.gaussian_filter(h,.7),np.clip(col,0,1),met.astype(np.float32),ro.astype(np.float32)
for a in sys.argv[1:]:
    n,z=a.split('-');H={'land':840,'square':1080,'tall':1388}[z];board(a,*globals()[n](H),H)
