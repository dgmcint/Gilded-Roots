from folk import *
pi=math.pi
def scrollset(A,x,y,a,L,turn,W,c1,c2,hl,depth=0,leafc=None,gold=False):
    """a C-scroll that throws off smaller ones, finished with fine liner strokes"""
    P=A.hook(x,y,a,L,turn);A.stroke(P,W,c1,c2,'comma',gold=gold)
    if not gold:
        q=[(p[0]-math.sin(a)*0,p[1]) for p in P];A.line([(P[i][0]+math.cos(i*.0)*0,P[i][1]) for i in range(8,len(P)-14)],W*.07,hl,.9)
    if depth<2:
        for f,k in((.30,.62),(.52,.50)):
            i=int(f*len(P));x0,y0=P[i-1];x1,y1=P[i+1];b=math.atan2(y1-y0,x1-x0);scrollset(A,x1,y1,b-turn*.75,L*k,-turn,W*k*1.05,c2 if depth%2 else c1,c1 if depth%2 else c2,hl,depth+1,leafc,gold)
    return P
def norwegian(A,kind):
    R,O,G,W,D,B,BL,GL=hx('a8402c'),hx('dd9c3c'),hx('4f6b3c'),hx('f5e8c8'),hx('6e2418'),hx('2c5266'),hx('aecbc8'),hx('cdd094');w,h=A.w,A.h
    def S(x,y,a,L,t,W0,c1,c2,d=0):
        P=A.hook(x,y,a,L,t*1.12,90,1.5);sd=1 if t>0 else -1
        if d<1:
            i=34;x0,y0=P[i-1];x1,y1=P[i+1];b=math.atan2(y1-y0,x1-x0);S(x1,y1,b-sd*.50,L*.58,-t*1.05,W0*.74,c1,c2,1)
        for i in range(12 if d else 40,74,7):   # teardrops along the outside of the curl, largest first
            x0,y0=P[i-1];x1,y1=P[i+1];b=math.atan2(y1-y0,x1-x0);k=1-(i-12)/86;q=W0*.62;X,Y=x1+math.sin(b)*q*sd,y1-math.cos(b)*q*sd;A.leaf(X,Y,b-sd*.62,L*.17*k,W0*.50*k,sd*.22,c1,c2)
        A.stroke(P,W0,c1,c2,'comma');A.line(P[7:-16],max(1,W0*.075),W,.95);x1,y1=P[-1];A.dot(x1,y1,W0*.24,c2);A.dot(x1,y1,W0*.10,W)
        return P
    if kind=='crest':
        cx=w/2
        S(cx-h*.02,h*.86,-pi*.955,h*1.30,-.62,h*.125,B,BL);S(cx-h*.02,h*.84,-pi*.83,h*1.28,1.02,h*.135,D,O);[A.leaf(cx,h*.82,-pi/2+t,h*(.62-.18*abs(t)),h*.13,t*.35+.001,G,GL,vein=W) for t in(-1.0,-.68,-.34,0)]
        for t,l,u in((-pi*.90,h*.95,.30),(-pi*.74,h*.80,.55),(-pi*.60,h*.60,.40)): A.line(A.hook(cx-4,h*.86,t,l,u),2.0,W,.95)
        for k in range(6): A.dot(cx-h*(.30+k*.085),h*(.955-.004*k*k*.2),3.6-k*.42,O)
        A.rose(w*.315,h*.30,h*.125,D,R,hx('f2c09a'));A.rose(w*.150,h*.60,h*.085,hx('8a5a1c'),O,hx('fae6b0'));A.rose(cx,h*.86,h*.125,D,R,hx('f2c09a'))
    elif kind=='corner':
        S(w*.16,h*.12,.06,w*.86,.80,w*.085,D,O);S(w*.12,h*.16,pi/2-.06,w*.86,-.80,w*.085,B,BL)
        for t in(-.42,0,.42): A.leaf(w*.17,h*.17,pi/4+t,w*(.40-.10*abs(t)),w*.085,t*.3+.001,G,GL,vein=W);A.rose(w*.15,h*.15,w*.115,D,R,hx('f2c09a'))
        pass
    elif kind=='band':
        for k in range(6):
            x=(k+.06)*w/6;s=1 if k%2 else -1;c=[(D,O),(B,BL),(G,GL)][k%3];P=A.hook(x,h/2+s*h*.20,-s*.55,w/7.4,s*.85,60);A.stroke(P,h*.26,*c,'comma')
            for i in(12,24,36): A.stroke(A.hook(*P[i],-s*1.3+s*i*.02,h*.34,-s*.5,16),h*.14,*c,'comma')
            A.line(P[6:-12],1.3,W,.9);A.dot(x+w/6*.88,h/2,h*.085,O);A.dot(x+w/6*.88,h/2,h*.035,W)
def swedish(A,kind):
    R,O,G,B,W,Y=hx('b03a24'),hx('e08a3c'),hx('4f7345'),hx('2f5878'),hx('fbf0d4'),hx('e6b84e');w,h=A.w,A.h
    def plume(x,y,a,L,c,n=5,sp=1.5):
        for i in range(n):
            t=(i-(n-1)/2)/((n-1)/2);k=1-.42*abs(t);P=A.hook(x,y,a+t*sp*.5,L*k,t*.85 or .01);A.stroke(P,L*.17*k,c[i%len(c)][0],c[i%len(c)][1],'leaf');A.line(P[5:-8],1.6,W,.9)
        A.dot(x,y,L*.06,Y)
    if kind=='crest':
        cx=w/2;T=[(R,hx('f2b48a')),(B,hx('a9c9d4')),(G,hx('cfd89a')),(O,hx('fbe0a0'))]
        A.stroke(A.curve((cx,h*.95),(cx,h*.8),(cx,h*.65),(cx,h*.46)),9,hx('2f4a2c'),G,'vine');plume(cx,h*.50,-pi/2,h*.48,T,7,2.3);P=A.hook(cx,h*.96,-pi*.83,h*1.25,.80);A.stroke(P,8,hx('2f4a2c'),G,'vine');A.spray(P,h*.17,h*.052,G,hx('cfd89a'),9);plume(P[-1][0],P[-1][1],pi*.62,h*.26,T[::-1],5,2.2)
        q=P[34];plume(q[0],q[1],-pi*.66,h*.40,[T[1],T[0],T[3]],7,2.1);P=A.hook(cx,h*.90,-pi*.975,h*1.15,-.16);A.stroke(P,6,hx('2f4a2c'),G,'vine');A.spray(P,h*.14,h*.045,G,hx('cfd89a'),10);A.daisy(P[-1][0],P[-1][1],h*.11,R,hx('f2b48a'),Y,11)
        P=A.hook(cx,h*.97,-pi*.5,h*.47,.01);A.stroke(P,10,hx('2f4a2c'),G,'vine');A.daisy(cx,h*.80,h*.125,B,hx('cfe0e2'),Y,12);A.daisy(cx,h*.80,h*.06,R,O,W,8)
    elif kind=='corner':
        T=[(R,hx('f2b48a')),(B,hx('a9c9d4')),(O,hx('fbe0a0'))];plume(w*.14,h*.14,pi/4,w*.60,T,7,1.55)
        for a,t in((.10,.35),(pi/2-.10,-.35)): P=A.hook(w*.14,h*.14,a,w*.82,t);A.stroke(P,5,hx('2f4a2c'),G,'vine');A.spray(P,w*.10,w*.034,G,hx('cfd89a'),10);A.daisy(P[-1][0],P[-1][1],w*.055,R,O,Y,8)
        A.daisy(w*.14,h*.14,w*.105,B,hx('cfe0e2'),Y,11)
    elif kind=='band':
        P=[(x,h/2+math.sin(x/w*4*pi)*h*.18) for x in np.linspace(-4,w+4,160)];A.line(P,2.6,hx('2f4a2c'),1,1)
        for k in range(8):
            x=(k+.5)*w/8;y=h/2+math.sin(x/w*4*pi)*h*.18
            if k%2: A.daisy(x,y,h*.30,*((R,hx('f2b48a')) if k%4==1 else (B,hx('a9c9d4'))),Y,9)
            else:
                for s in(1,-1): A.leaf(x-w*.012,y,s*.62,h*.50,h*.17,-s*.14,G,hx('cfd89a'));A.leaf(x-w*.012,y,pi+s*.62,h*.40,h*.14,s*.14,G,hx('cfd89a'))
def german(A,kind):
    R,Y,G,B,K,W=hx('ad3526'),hx('dca23a'),hx('556b3a'),hx('34506c'),hx('2b1c12'),hx('f8ecd0');w,h=A.w,A.h;E=(K,1.5,.85)
    def heart(x,y,s,c1,c2):
        for sd in(1,-1): P=A.curve((x,y+s*.95),(x+sd*s*1.35,y+s*.15),(x+sd*s*1.05,y-s*.85),(x,y-s*.28));A.stroke(P,s*.60,c1,c2,'s')
        c=A.c;c.move_to(x,y+s);c.curve_to(x+s*1.5,y+s*.1,x+s*1.2,y-s*1.05,x,y-s*.42);c.curve_to(x-s*1.2,y-s*1.05,x-s*1.5,y+s*.1,x,y+s);g=A.g;g.save();g.set_operator(ca.OPERATOR_DEST_OUT);g.append_path(c.copy_path());g.fill();g.restore();c.set_source_rgb(*c1);c.fill_preserve();c.set_source_rgba(*K,.85);c.set_line_width(2);c.stroke()
        for k in range(16): a=k*pi/8;A.dot(x+math.cos(a)*s*.62,y-s*.04+math.sin(a)*s*.42,1.9,W)
        A.tulip(x,y+s*.50,-pi/2,s*.72,Y,hx('f3d38a'),hx('f7ead0'),R)
    def bird(x,y,s,d):
        S=lambda pts,wd,c1,c2,p='leaf':A.stroke(A.curve(*[(x+d*a*s,y+b*s) for a,b in pts]),wd*s,c1,c2,p,E if 0 else None)
        for i in range(4): S([(-.35,.10),(-.75,.05+i*.07),(-1.05,.12+i*.12),(-1.35,.02+i*.20)],.13,[R,Y,B,G][i],W if i%2 else Y)
        S([(-.5,.12),(-.2,.55),(.42,.50),(.56,-.18)],.52,B,hx('8fa9b8'),'s');S([(.30,.05),(.36,-.35),(.52,-.52),(.72,-.42)],.36,R,hx('e2825a'),'s');S([(-.42,.02),(-.1,-.10),(.16,.05),(.28,.30)],.26,Y,hx('f3d38a'));S([(-.40,.12),(-.1,.06),(.1,.16),(.2,.36)],.14,G,hx('b9c07e'))
        S([(.76,-.42),(.86,-.42),(.94,-.38),(1.0,-.32)],.12,Y,Y,'comma');A.dot(x+d*.62*s,y-.45*s,.045*s,W);A.dot(x+d*.63*s,y-.45*s,.024*s,K)
        for q in(.02,.16): A.line([(x+d*q*s,y+.42*s),(x+d*(q+.03)*s,y+.72*s)],1.8,K)
    def vine(P,n=10): A.stroke(P,5,hx('2f3d1c'),G,'vine');A.spray(P,A.lf,A.lf*.36,G,hx('b9c07e'),n)
    if kind=='crest':
        A.lf=h*.11;cx=w/2;P=A.hook(cx,h*.86,-pi*.80,h*1.00,.10);vine(P);A.tulip(P[-1][0],P[-1][1],-pi*.42,h*.24,B,hx('8fa9b8'),hx('f3d38a'),R)
        P=A.hook(cx,h*.90,-pi*.975,h*1.42,.02);vine(P,11);A.daisy(P[-1][0],P[-1][1],h*.115,R,hx('e2825a'),Y,9);A.daisy(P[44][0],P[44][1]-h*.005,h*.085,Y,hx('f3d38a'),R,8)
        bird(w*.165,h*.49,h*.20,1);A.mir_heart=(cx,h*.64,h*.27);P=A.hook(cx,h*.44,-pi/2,h*.10,.01);vine(P,40);A.tulip(cx,h*.47,-pi/2,h*.36,R,hx('e2825a'),Y)
        heart(cx,h*.66,h*.25,R,hx('c9583c'))
    elif kind=='corner':
        A.lf=w*.085
        for a,t in((.16,.30),(pi/2-.16,-.30)): P=A.hook(w*.16,h*.16,a,w*.78,t);vine(P);A.tulip(P[-1][0],P[-1][1],a+t*.9,w*.16,R if t>0 else B,hx('e2825a') if t>0 else hx('8fa9b8'),Y)
        A.tulip(w*.18,h*.18,pi/4,w*.36,R,hx('e2825a'),Y);heart(w*.16,h*.15,w*.105,Y,Y)
    elif kind=='band':
        for k in range(6):
            x=(k+.5)*w/6;s=1 if k%2 else -1;P=A.curve((x-w/12,h/2),(x-w/30,h/2+s*h*.42),(x+w/30,h/2+s*h*.42),(x+w/12,h/2));A.line(P,2.4,hx('2f3d1c'),1,1);A.tulip(x,h/2+s*h*.30,-s*pi/2,h*.50,*((R,hx('e2825a'),Y) if k%2 else (B,hx('8fa9b8'),Y)));A.dot(x+w/12,h/2,3.4,Y)
def danish(A,kind):
    D,M,L=hx('17306a'),hx('3d62a6'),hx('a9c2e2');w,h=A.w,A.h
    def mum(x,y,R0):
        for n,r,o in((15,1,0),(12,.70,.1),(8,.42,.2)): A.daisy(x,y,R0*r,D if n!=12 else M,L,D,n,o)
        for a in np.linspace(0,2*pi,16): A.line([(x+math.cos(a)*R0*.3,y+math.sin(a)*R0*.3),(x+math.cos(a)*R0*.9,y+math.sin(a)*R0*.9)],.8,D,.6)
    def sprig(P,l): A.stroke(P,3.4,D,M,'vine');A.spray(P,l,l*.34,D,hx('7f9fd0'),9,.85,'leaf')
    if kind=='crest':
        cx=w/2
        for a,t,l in((-pi*.86,.55,1.25),(-pi*.97,-.25,1.35),(-pi*.70,.8,.8)): P=A.hook(cx,h*.86,a,h*l,t);sprig(P,h*.115);A.daisy(P[-1][0],P[-1][1],h*.075,D,L,M,9)
        q=A.hook(cx,h*.86,-pi*.86,h*1.25,.55)[40];mum(q[0],q[1]-h*.02,h*.135);mum(cx,h*.52,h*.25)
        for t in(-.95,-.62): A.leaf(cx,h*.88,-pi/2+t,h*.40,h*.12,.12,D,L)
        for k in range(5): A.dot(cx-k*13,h*.95,3.6-k*.5,D)
    elif kind=='corner':
        for a,t in((.14,.30),(pi/2-.14,-.30),(pi/4,.01)): P=A.hook(w*.15,h*.15,a,w*(.80 if t!=.01 else .5),t);sprig(P,w*.085);A.daisy(P[-1][0],P[-1][1],w*.05,D,L,M,9)
        mum(w*.17,h*.17,w*.15)
    elif kind=='band':   # a ribbon of small leaves between two lines
        A.line([(x,h*.10) for x in np.linspace(0,w,200)],2.4,D,1,1);A.line([(x,h*.90) for x in np.linspace(0,w,200)],2.4,D,1,1)
        for k in range(16):
            x=k*w/16
            for s in(1,-1): A.leaf(x+3,h/2,s*.60,h*.46,h*.17,-s*.10,D,L)
            A.leaf(x+2,h/2,0,h*.50,h*.15,0.01,D,L)
            A.dot(x+w/16-5,h/2,2.6,D)
def french(A,kind,rosy=False):
    w,h=A.w,A.h;PK,PL,PD=hx('c96f7c'),hx('f8d9d4'),hx('93404f');G,GL=hx('6f8559'),hx('c6d0a0')
    def feather(P,L,W,side,i0=8,i1=62,step=6,open_=.85):
        for i in range(i0,i1,step):
            x0,y0=P[i-1];x1,y1=P[i+1];b=math.atan2(y1-y0,x1-x0);k=math.sin(math.pi*(i-i0+step)/(i1-i0+2*step))**.6;A.stroke(A.hook(x1,y1,b+side*open_,L*k,-side*.42,24),W*k,0,0,'comma',gold=True) if 0 else A.leaf(x1,y1,b+side*open_,L*k,W*k,side*.20,gold=True)
    def C(x,y,a,L,t,W,feat=1,kid=1):
        P=A.hook(x,y,a,L,t,90,1.6);sd=1 if t>0 else -1
        if feat: feather(P,L*.185,W*1.0,-sd)
        if kid:
            i=44;x0,y0=P[i-1];x1,y1=P[i+1];b=math.atan2(y1-y0,x1-x0);C(x1,y1,b-sd*.55,L*.46,-t,W*.72,1,0)
        A.stroke(P,W,(0,0,0),(0,0,0),'comma',gold=True);A.dot(P[-1][0],P[-1][1],W*.34,None,True);return P
    def shell(x,y,a,R0):
        for k in range(9): t=(k-4)/4;u=a+t*1.25;A.leaf(x+math.cos(u)*R0*.16,y+math.sin(u)*R0*.16,u,R0*(.86-.16*t*t),R0*.20,t*.05+.001,gold=True);A.dot(x+math.cos(u)*R0*(1.10-.16*t*t),y+math.sin(u)*R0*(1.10-.16*t*t),R0*.045,None,True)
        for s in(1,-1): C(x-math.sin(a)*s*R0*.10,y+math.cos(a)*s*R0*.10,a+s*2.15,R0*1.0,-s*1.15,R0*.15,0,0)
        A.dot(x,y,R0*.12,None,True)
    def rosev(x,y,r):
        for a in(-2.5,-.45,.75,2.3): A.leaf(x,y,a,r*1.75,r*.62,.14,G,GL,vein=hx('e6ecc8'))
        A.rose(x,y,r,PD,PK,PL,6)
    if kind=='crest':
        cx=w/2;C(cx-h*.20,h*.74,-pi*.90,h*1.22,1.00,h*.062);C(cx-h*.17,h*.84,pi*.985,h*.95,-1.0,h*.052);shell(cx,h*.60,-pi/2,h*.40)
        for k in range(10): t=k/9;A.dot(cx-h*.42-t*h*.86,h*(.30-.14*math.sin(t*pi)),1.6+2.2*math.sin(t*pi),None,True)
        if rosy:
            for x,y,r in((cx,h*.80,h*.12),(cx-h*.24,h*.86,h*.085),(cx+h*.24,h*.86,h*.085),(cx-h*.44,h*.80,h*.06)): rosev(x,y,r)
    elif kind=='corner':
        for s in(1,-1):
            f=(lambda a:a) if s>0 else (lambda a:pi/2-a);C(*((w*.22,h*.12) if s>0 else (w*.12,h*.22)),f(.02),w*.84,s*.78,w*.040);C(w*.24,h*.24,f(pi/4-.42),w*.42,-s*1.15,w*.032,1,0)
        shell(w*.15,h*.15,pi/4,w*.22)
        if rosy: rosev(w*.14,h*.14,w*.085);rosev(w*.52,h*.075,w*.042);rosev(w*.075,h*.52,w*.042)
    elif kind=='band':
        for k in range(6):
            x=(k+.10)*w/6;s=1 if k%2 else -1;P=A.hook(x,h/2+s*h*.20,-s*.50,w/7.0,s*.95,60,1.5);feather(P,h*.27,h*.10,s,8,44,6,1.0);A.stroke(P,h*.13,(0,0,0),(0,0,0),'comma',gold=True);A.dot(P[-1][0],P[-1][1],h*.05,None,True)
            if rosy: rosev(x+w/6*.88,h/2,h*.15 if k%2 else h*.12)
            else: A.dot(x+w/6*.88,h/2,h*.075,None,True);[A.dot(x+w/6*.88+q,h/2,h*.035,None,True) for q in(-9,9)]
def italian(A,kind):
    w,h=A.w,A.h;GD=(0,0,0);R,RL,B,BL,G,GL=hx('8f2f2a'),hx('dc9a7e'),hx('2c4a7a'),hx('9fb6d2'),hx('4e6f46'),hx('b9c88f')
    def ac(x,y,a,L,t,W,c1,c2,d=0):  # Florentine acanthus: colored leaves growing from a gold stem
        P=A.hook(x,y,a,L,t,90,1.25);A.stroke(P,W*.30,GD,GD,'vine',gold=True)
        for i in range(6,80,9):
            x0,y0=P[i-1];x1,y1=P[i+1];b=math.atan2(y1-y0,x1-x0);k=1-i/110
            for sd in(1,-1): A.leaf(x1,y1,b+sd*.72,L*.21*k,W*.78*k,-sd*.16,c1,c2,vein=hx('fff4d8'))
        A.daisy(P[-1][0],P[-1][1],W*.95,c1,c2,hx('e8c468'),7);A.dot(P[-1][0],P[-1][1],W*.22,GD,True)
        if d<1: i=40;x0,y0=P[i-1];x1,y1=P[i+1];b=math.atan2(y1-y0,x1-x0);ac(x1,y1,b-(1 if t>0 else -1)*.9,L*.56,-t,W*.8,*((B,BL) if c1==R else (R,RL)),d+1)
        return P
    if kind=='crest':
        cx=w/2;ac(cx,h*.90,-pi*.87,h*1.30,.82,h*.10,G,GL);ac(cx,h*.90,-pi*.985,h*1.25,-.22,h*.085,B,BL);ac(cx,h*.80,-pi*.66,h*.66,.95,h*.08,R,RL)
        for k in range(7): t=(k-3)/3;A.stroke(A.hook(cx,h*.80,-pi/2+t*.85,h*(.52-.12*abs(t)),t*.6 or .01,30),h*.10,*((R,RL) if k%2 else (B,BL)),'leaf')
        A.daisy(cx,h*.80,h*.115,R,RL,hx('e8c468'),10);A.dot(cx,h*.80,h*.035,GD,True)
        for k in range(8): A.dot(cx-h*.22-k*h*.15,h*.975,3.4-.25*k,GD,True)
    elif kind=='corner':
        ac(w*.13,h*.13,.12,w*.80,.60,w*.055,R,RL);ac(w*.13,h*.13,pi/2-.12,w*.80,-.60,w*.055,B,BL)
        for t in(-.6,0,.6): A.stroke(A.hook(w*.13,h*.13,pi/4+t,w*.34,t or .01,28),w*.07,G,GL,'leaf')
        A.daisy(w*.14,h*.14,w*.085,R,RL,hx('e8c468'),10);A.dot(w*.14,h*.14,w*.028,GD,True)
    elif kind=='band':
        P=[(x,h/2+math.sin(x/w*6*pi)*h*.20) for x in np.linspace(-4,w+4,220)]
        for i in range(len(P)-1): A.g.move_to(*P[i]);A.g.line_to(*P[i+1])
        A.g.set_line_width(3.2);A.g.set_source_rgba(0,0,0,1);A.g.stroke()
        for k in range(12):
            x=(k+.5)*w/12;y=h/2+math.sin(x/w*6*pi)*h*.20;b=math.atan(math.cos(x/w*6*pi)*.5);c=[(R,RL),(G,GL),(B,BL)][k%3]
            for s in(1,-1): A.leaf(x,y,b+s*.70,h*.50,h*.19,-s*.16,*c,vein=hx('fff4d8'))
            A.dot(x,y,h*.05,GD,True)
def russian(A,kind):
    w,h=A.w,A.h;GD=(0,0,0);R,RL,G=hx('b81f14'),hx('f07a48'),hx('3c6a34')
    def grass(P,L,W,step=8):
        for i in range(5,len(P)-3,step):
            x0,y0=P[i-1];x1,y1=P[i+1];b=math.atan2(y1-y0,x1-x0);k=1-.4*i/len(P)
            for sd in(1,-1): A.leaf(x1,y1,b+sd*.52,L*k*1.15,W*k*.74,-sd*.34,gold=True)
    def berry(x,y,r,a=0,straw=0):
        if straw:
            c=A.c;c.save();c.translate(x,y);c.rotate(a);c.scale(1.12,1);c.new_path();c.arc(0,0,r*.98,0,7);c.restore();c.set_source_rgb(*R);c.fill()
            for s in(1,-1): A.stroke(A.curve((x-math.cos(a)*r,y-math.sin(a)*r),(x-math.sin(a)*s*r*1.2-math.cos(a)*r*.5,y+math.cos(a)*s*r*1.2-math.sin(a)*r*.5),(x-math.sin(a)*s*r*.9+math.cos(a)*r*.6,y+math.cos(a)*s*r*.9+math.sin(a)*r*.6),(x+math.cos(a)*r*1.3,y+math.sin(a)*r*1.3)),r*1.25,R,RL if s<0 else R,'s')
            for i in range(-1,3):
                for j in range(-1,2): u,v=i*r*.42+(j%2)*r*.2,j*r*.46;A.dot(x+math.cos(a)*u-math.sin(a)*v,y+math.sin(a)*u+math.cos(a)*v,r*.055,hx('f8d878'))
            for t in(-.9,-.3,.3,.9): A.stroke(A.hook(x-math.cos(a)*r*.9,y-math.sin(a)*r*.9,a+pi+t,r*.75,.3,14),r*.26,GD,GD,'comma',gold=True)
        else: A.dot(x,y,r,R);A.stroke(A.curve((x-r*.5,y+r*.1),(x-r*.6,y-r*.4),(x-r*.1,y-r*.75),(x+r*.4,y-r*.5),20),r*.34,RL,hx('f8b088'),'s');A.dot(x+r*.25,y+r*.2,r*.10,hx('3a0a06'))
    if kind=='crest':
        cx=w/2
        for a,t,l in((-pi*.83,.78,1.35),(-pi*.985,-.20,1.40),(-pi*.66,.85,.80)): P=A.hook(cx,h*.88,a,h*l,t);A.stroke(P,h*.026,GD,GD,'vine',gold=True);grass(P,h*.21,h*.062);berry(P[-1][0],P[-1][1],h*.055);berry(P[50][0]+h*.07,P[50][1]-h*.05,h*.034);berry(P[30][0]-h*.02,P[30][1]+h*.09,h*.034)
        P=A.hook(cx,h*.93,-pi*.90,h*.95,.15);berry(P[62][0],P[62][1],h*.085,-pi*.80,1)
        for t in(-.75,-.38): A.stroke(A.hook(cx,h*.82,-pi/2+t,h*.46,t*.6,30),h*.085,R,RL,'leaf')
        A.stroke(A.hook(cx,h*.86,-pi/2,h*.56,.01),h*.12,R,RL,'leaf');berry(cx,h*.80,h*.11,-pi/2,1)
    elif kind=='corner':
        for a,t in((.14,.42),(pi/2-.14,-.42)): P=A.hook(w*.12,h*.12,a,w*.92,t);A.stroke(P,w*.022,GD,GD,'vine',gold=True);grass(P,w*.13,w*.036);berry(P[-1][0],P[-1][1],w*.034);berry(P[44][0]+(0 if t>0 else w*.06),P[44][1]+(w*.06 if t>0 else 0),w*.024)
        for t in(-.45,.45): A.stroke(A.hook(w*.16,h*.16,pi/4+t,w*.36,t,28),w*.055,GD,GD,'comma',gold=True)
        berry(w*.25,h*.25,w*.075,pi/4,1)
    elif kind=='band':
        P=[(x,h/2+math.sin(x/w*8*pi)*h*.17) for x in np.linspace(-4,w+4,260)]
        for i in range(len(P)-1): A.g.move_to(*P[i]);A.g.line_to(*P[i+1])
        A.g.set_line_width(3);A.g.set_source_rgba(0,0,0,1);A.g.stroke()
        for k in range(16):
            x=(k+.5)*w/16;y=h/2+math.sin(x/w*8*pi)*h*.17;b=math.atan(math.cos(x/w*8*pi)*.6)
            for s in(1,-1): A.leaf(x,y,b+s*.55,h*.54,h*.13,-s*.28,gold=True)
            if k%2: berry(x+w/32,h/2-math.sin(x/w*8*pi)*h*.18,h*.085)
def wave(A,n):
    w,h=A.w,A.h;y0=lambda x:h/2+math.sin(x/w*8*pi)*h*.20;P=[(x,y0(x)) for x in np.linspace(-4,w+4,260)];gold=n!='nor';CS=[(hx('6e2418'),hx('dd9c3c')),(hx('2c5266'),hx('aecbc8')),(hx('4f6b3c'),hx('cdd094'))]
    if gold:
        for i in range(len(P)-1): A.g.move_to(*P[i]);A.g.line_to(*P[i+1])
        A.g.set_line_width(3);A.g.set_source_rgba(0,0,0,1);A.g.stroke()
    else: A.line(P,3,hx('e9d3a0'),1,1)
    for k in range(16):
        x=(k+.5)*w/16;y=y0(x);b=math.atan(math.cos(x/w*8*pi)*.65);up=-1 if math.sin(x/w*8*pi)>0 else 1
        for s in(1,-1): A.leaf(x,y,b+s*.62,h*.50,h*.17,-s*.22,*(() if gold else CS[k%3]),gold=gold,**({} if gold else {'vein':hx('f5e8c8')}))
        if k%2:
            X=x+w/32;Y=h/2-math.sin(X/w*8*pi)*h*.22
            if n=='frr': A.rose(X,Y,h*.15,hx('93404f'),hx('c96f7c'),hx('f8d9d4'),6)
            elif n=='nor': A.rose(X,Y,h*.15,hx('6e2418'),hx('a8402c'),hx('f2c09a'),6)
            else: [A.dot(X+q*8,Y,h*(.065 if q==0 else .035),None,True) for q in(-1,0,1)]
F={'nor':norwegian,'swe':swedish,'ger':german,'dan':danish,'fre':lambda a,k:french(a,k),'frr':lambda a,k:french(a,k,True),'ita':italian,'rus':russian}
def make(n,kind,sc=2):
    w,h={'crest':(860,400),'corner':(330,330),'band':(960,72)}[kind];A=Art(w,h,sc,seed=sum(map(ord,n+kind)));f=F[n]
    if kind=='crest':
        for c in(A.c,A.g): c.translate(w*.065,h*.085);c.scale(.87,.87)
    if kind=='corner':
        for c in(A.c,A.g): c.translate(4,4);c.scale(.90,.90)
    if kind=='band' and n in('nor','fre','frr'): wave(A,n)
    elif kind=='band': f(A,kind)
    if kind!='band': f(A,kind);im=A.finish(mirror=kind=='crest');return im
    im=A.finish(wob=0)   # keeps the ends matching
    return im
if __name__=='__main__':
    import sys
    from concurrent.futures import ProcessPoolExecutor as X
    js=[(n,k) for n in (sys.argv[1].split(',') if len(sys.argv)>1 else F) for k in('crest','corner','band')]
    with X(2) as p: R=list(p.map(make,*zip(*js)))
    for (n,k),im in zip(js,R): im.resize((im.width*3//4,im.height*3//4),3).save(f'img/h-{n}-{k}.webp',quality=82,method=6)
    BG={'nor':'2c4a4c','swe':'7c2a1e','ger':'d9c79c','dan':'f2f4f6','fre':'23406b','frr':'f4ead8','ita':'f0e6cc','rus':'14100e'};ns=list(dict.fromkeys(n for n,_ in js));S=Image.new('RGB',(1240*2,430*((len(ns)+1)//2)),'white')
    for i,n in enumerate(ns):
        t=Image.new('RGB',(1230,420),tuple(int(BG[n][j:j+2],16) for j in(0,2,4)));g=dict(zip(js,R));a=g[(n,'crest')].resize((700,326),3);t.paste(a,(0,0),a);a=g[(n,'corner')].resize((330,330),3);t.paste(a,(860,10),a);a=g[(n,'band')].resize((960,72),3);t.paste(a,(10,340),a);S.paste(t,(i%2*1240,i//2*430))
    S.save('/tmp/her.jpg',quality=90)
