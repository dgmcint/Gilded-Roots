import sys,math,numpy as np,hf,bpy
from hf import X,Y,N,dome,torus,bevel,beads,groove,mask,spiral
from scipy import ndimage as nd
import rend
R=np.hypot(X-50,Y-50);A=np.arctan2(Y-50,X-50)
def key():
    h=np.zeros_like(X)
    def add(z): 
        nonlocal h;h=np.maximum(h,z)
    for t in np.linspace(0,2*math.pi,9)[:-1]:   # pierced bow: ring plus two inner scrolls
        pass
    add(torus(50,20,13.5,3.1,5.2));add(torus(44.6,20,5.4,1.7,4));add(torus(55.4,20,5.4,1.7,4));add(dome(50,5.2,3.6,5.5))
    for y,r,k in((35.6,4.6,6),(39.4,3.5,5),(42.4,4.2,5.6)): d=(Y-y)/1.9;add(np.where((np.abs(d)<1)&(np.abs(X-50)<r),k*np.sqrt(np.clip(1-d*d,0,1))*np.sqrt(np.clip(1-((X-50)/r)**2,0,1))**.6,0))
    s=(Y>36)&(Y<93);add(np.where(s&(np.abs(X-50)<2.6),4.4*np.sqrt(np.clip(1-((X-50)/2.6)**2,0,1)),0));add(dome(50,93,2.9,4.6))
    b=((X>50)&(X<65)&(Y>77)&(Y<89.5));b&=~((X>56)&(X<59.4)&(Y>77)&(Y<82));b&=~((X>60.5)&(Y>82.2)&(Y<84.6));b&=~((X>55)&(X<58)&(Y>86));add(3.*bevel(b.astype(float),1.1));m=(h>.25).astype(np.float32);return m,h
def button(n=4,flat=0):
    m=(R<40).astype(np.float32);h=9*np.sqrt(np.clip(1-(R/40)**4,0,1));h=np.where(R<30,h-2.6*np.sqrt(np.clip(1-((30-R)/30-1)**2*0-(R/30)**2,0,1))**.6,h);h+=np.where(np.abs(R-34)<1.2,-.7,0)
    for k in range(n): a=k*2*math.pi/n+math.pi/4;d=np.hypot(X-50-9*math.cos(a),Y-50-9*math.sin(a));h=np.where(d<3.6,.2,h);h=np.where((d>=3.6)&(d<4.8),h-.7*(4.8-d),h)
    return m,nd.gaussian_filter(h,1.5)*m
def seal():
    rng=np.random.default_rng(6);e=40+2.6*np.sin(3*A+1)+1.9*np.sin(5*A+2.2)+1.1*np.sin(9*A);m=(R<e).astype(np.float32);d=np.clip((e-R)/7.5,0,1);h=8.5*np.sqrt(np.clip(1-(1-d)**2,0,1));w=np.clip((31-R)/2.2,0,1);h=h*(1-w)+4.6*w;h=np.maximum(h,np.where(np.abs(R-26.5)<1.0,4.6+1.5*np.sqrt(np.clip(1-((R-26.5)/1.0)**2,0,1)),0))
    h=np.maximum(h,beads([(50+23.4*math.cos(t),50+23.4*math.sin(t)) for t in np.arange(0,6.283,6.283/44)],.85,5.8)*(R<30));h+=nd.gaussian_filter(rng.normal(size=h.shape),9)*5*m;return m,h
def locket():
    cx,cy=50,57;q=((X-cx)/29)**2+((Y-cy)/34)**2;m=q<1;h=np.where(m,11*np.clip(1-q,0,1)**.42,0);r=np.sqrt(q);h+=np.where(np.abs(r-.83)<.028,1.1*np.sqrt(np.clip(1-((r-.83)/.028)**2,0,1)),0)
    def eng(c):
        for s in(1,-1):
            spiral(c,50,80,-math.pi/2+s*.55,23,-s*1,2.1,.75);spiral(c,50,80,-math.pi/2+s*1.15,17,-s,2.1,.65);spiral(c,50,62,-math.pi/2+s*.5,19,-s,2.2,.65)
        for k in range(8):
            c.save();c.translate(50,44);c.rotate(k*math.pi/4);c.move_to(1,0);c.curve_to(3,-2.4,6,-1.8,7.4,0);c.curve_to(6,1.8,3,2.4,1,0);c.fill();c.restore()
    h+=groove(mask(eng),1.9,.16)*(r<.78);h=np.maximum(h,torus(50,17.5,6.2,1.5,3.4));h=np.maximum(h,np.where((np.abs(X-50)<3)&(Y>21)&(Y<25.5),5,0));return (h>.3).astype(np.float32),h
def plastic(col,rough=.22,sss=.2,mott=0.):
    m=bpy.data.materials.new('p');m.use_nodes=True;nt=m.node_tree;b=nt.nodes['Principled BSDF'];b.inputs['Roughness'].default_value=rough;b.inputs['Subsurface Weight'].default_value=sss;b.inputs['Coat Weight'].default_value=.35;L=nt.links.new;n=nt.nodes.new('ShaderNodeTexNoise');n.inputs['Scale'].default_value=.55;n.inputs['Detail'].default_value=7;n.inputs['Distortion'].default_value=2.2;tc=nt.nodes.new('ShaderNodeTexCoord');L(tc.outputs['Object'],n.inputs['Vector']);r=nt.nodes.new('ShaderNodeValToRGB');r.color_ramp.elements[0].position=.36;r.color_ramp.elements[1].position=.66;r.color_ramp.elements[0].color=(*[c*(1-mott) for c in col],1);r.color_ramp.elements[1].color=(*[min(1,c*(1+mott*1.4)) for c in col],1);L(n.outputs[0],r.inputs[0]);L(r.outputs[0],b.inputs['Base Color']);return m
def go(name,f,mat,px=420):
    m,h=f();s=rend.scene(px,px,11.6,11.6,90);k=m>.5;H=nd.gaussian_filter(np.where(k,h,0)*.105,.8);rend.mesh(s,(X-50)/10,-(Y-50)/10,H,nd.binary_dilation(k),{'cav':rend.cavity(h,m)},mat());rend.catcher(s,40);s.render.filepath=f'out/k-{name}.png';bpy.ops.render.render(write_still=True)
go('key',key,lambda:rend.metal(*rend.BR,.27));go('locket',locket,lambda:rend.metal((.93,.66,.30),(.10,.05,.015),.17));go('seal',seal,lambda:plastic((.36,.012,.016),.24,.25,.12));go('horn',button,lambda:plastic((.13,.052,.022),.18,.1,.62));go('pearl',lambda:button(2),lambda:plastic((.80,.74,.66),.14,.5,.10))
