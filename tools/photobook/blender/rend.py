import bpy,sys,numpy as np,math,hf
from scipy import ndimage as nd
from PIL import Image
def scene(px,py,sx,sy,samples=160):
    bpy.ops.wm.read_factory_settings(use_empty=True);s=bpy.context.scene;s.render.engine='CYCLES';c=s.cycles;c.samples=samples;c.use_denoising=True
    try:c.denoiser='OPENIMAGEDENOISE'
    except Exception:c.use_denoising=False
    c.max_bounces=6;s.render.film_transparent=True;s.render.resolution_x=px;s.render.resolution_y=py;s.render.image_settings.file_format='PNG';s.render.image_settings.color_mode='RGBA';s.view_settings.view_transform='AgX';s.view_settings.look='AgX - Medium High Contrast';s.render.threads_mode='AUTO'
    cam=bpy.data.cameras.new('c');cam.type='ORTHO';cam.ortho_scale=max(sx,sy);o=bpy.data.objects.new('c',cam);o.location=(0,0,50);s.collection.objects.link(o);s.camera=o
    w=bpy.data.worlds.new('w');s.world=w;w.use_nodes=True;nt=w.node_tree;bg=nt.nodes['Background'];tc=nt.nodes.new('ShaderNodeTexCoord');sep=nt.nodes.new('ShaderNodeSeparateXYZ');r=nt.nodes.new('ShaderNodeValToRGB');nt.links.new(tc.outputs['Generated'],sep.inputs[0]);ma=nt.nodes.new('ShaderNodeMath');ma.operation='MULTIPLY_ADD';ma.inputs[1].default_value=.5;ma.inputs[2].default_value=.5;nt.links.new(sep.outputs['Y'],ma.inputs[0]);nt.links.new(ma.outputs[0],r.inputs[0]);nt.links.new(r.outputs[0],bg.inputs[0]);e=r.color_ramp.elements;e[0].color=(.03,.025,.02,1);e[1].color=(.75,.78,.85,1);k=e.new(.5);k.color=(.16,.14,.12,1);bg.inputs[1].default_value=.75
    def area(loc,size,en,col,sy=None):
        l=bpy.data.lights.new('a','AREA');l.energy=en;l.size=size;l.color=col
        if sy:l.shape='RECTANGLE';l.size_y=sy
        q=bpy.data.objects.new('a',l);q.location=loc;import mathutils;q.rotation_euler=(-mathutils.Vector(loc)).to_track_quat('-Z','Y').to_euler();s.collection.objects.link(q)
    area((-14,16,20),7,2600,(1,.95,.86));area((18,4,12),3,420,(.8,.88,1),14);area((-3,-19,9),12,260,(1,.85,.65),2);area((2,7,30),5,500,(1,1,1),2)
    return s
def mesh(s,X,Y,Z,keep,attr,mat):
    n,mm=Z.shape;idx=-np.ones(n*mm,int);V=np.c_[X.ravel(),Y.ravel(),Z.ravel()];q=keep[:-1,:-1]&keep[1:,:-1]&keep[:-1,1:]&keep[1:,1:];i,j=np.nonzero(q);a=i*mm+j;F=np.c_[a+mm,a+mm+1,a+1,a];u=np.unique(F);idx[u]=np.arange(len(u));me=bpy.data.meshes.new('m');F2=idx[F];me.vertices.add(len(u));me.vertices.foreach_set('co',V[u].ravel());me.loops.add(F2.size);me.loops.foreach_set('vertex_index',F2.ravel());me.polygons.add(len(F2));me.polygons.foreach_set('loop_start',np.arange(0,F2.size,4));me.update();me.polygons.foreach_set('use_smooth',np.ones(len(F2),bool))
    for k,v in attr.items(): at=me.attributes.new(k,'FLOAT','POINT');at.data.foreach_set('value',v.ravel()[u].astype(np.float32))
    o=bpy.data.objects.new('m',me);s.collection.objects.link(o);me.materials.append(mat);return o
def metal(base,dark,rough=.24,met=1.):
    m=bpy.data.materials.new('x');m.use_nodes=True;nt=m.node_tree;b=nt.nodes['Principled BSDF'];L=nt.links.new;N=nt.nodes.new
    at=N('ShaderNodeAttribute');at.attribute_name='cav';no=N('ShaderNodeTexNoise');no.inputs['Scale'].default_value=2.2;no.inputs['Detail'].default_value=9;tc=N('ShaderNodeTexCoord');L(tc.outputs['Object'],no.inputs['Vector'])
    add=N('ShaderNodeMath');add.operation='MULTIPLY_ADD';add.inputs[1].default_value=.5;L(no.outputs[0],add.inputs[0]);sb=N('ShaderNodeMath');sb.operation='SUBTRACT';sb.inputs[1].default_value=.25;L(at.outputs['Fac'],sb.inputs[0]);L(sb.outputs[0],add.inputs[2])
    mx=N('ShaderNodeMix');mx.data_type='RGBA';mx.inputs['A'].default_value=(*base,1);mx.inputs['B'].default_value=(*dark,1);cl=N('ShaderNodeClamp');L(add.outputs[0],cl.inputs[0]);L(cl.outputs[0],mx.inputs['Factor']);L(mx.outputs['Result'],b.inputs['Base Color'])
    rr=N('ShaderNodeMapRange');rr.inputs['To Min'].default_value=rough;rr.inputs['To Max'].default_value=.62;L(cl.outputs[0],rr.inputs[0]);L(rr.outputs[0],b.inputs['Roughness']);b.inputs['Metallic'].default_value=met
    n2=N('ShaderNodeTexNoise');n2.inputs['Scale'].default_value=1.1;n2.inputs['Detail'].default_value=3;L(tc.outputs['Object'],n2.inputs['Vector']);bp=N('ShaderNodeBump');bp.inputs['Strength'].default_value=.22;bp.inputs['Distance'].default_value=.12;L(n2.outputs[0],bp.inputs['Height']);n3=N('ShaderNodeTexNoise');n3.inputs['Scale'].default_value=38;mp=N('ShaderNodeMapping');mp.inputs['Scale'].default_value=(1,.06,1);mp.inputs['Rotation'].default_value=(0,0,.6);L(tc.outputs['Object'],mp.inputs[0]);L(mp.outputs[0],n3.inputs['Vector']);b2=N('ShaderNodeBump');b2.inputs['Strength'].default_value=.07;b2.inputs['Distance'].default_value=.02;L(n3.outputs[0],b2.inputs['Height']);L(bp.outputs[0],b2.inputs['Normal']);L(b2.outputs[0],b.inputs['Normal']);return m
def catcher(s,sz,z=0):
    bpy.ops.mesh.primitive_plane_add(size=sz,location=(0,0,z));o=bpy.context.object;o.is_shadow_catcher=True;return o
BR=((.90,.60,.235),(.09,.042,.014));IR=((.16,.15,.145),(.05,.032,.022))
def cavity(h,m,a=9,b=2.2):
    c=np.clip((nd.gaussian_filter(h,a)-h)*b/3,0,1);return np.where(m>.5,np.clip(c,0,1),.6)
def fit(name,f,out,px,samples=160,mat=BR,rough=.24,hs=.105):
    m,h=f();n=hf.N;s=scene(px,px,11.6,11.6,samples);x=(hf.X-50)/10;y=-(hf.Y-50)/10;k=m>.5;e=nd.binary_dilation(k,iterations=1);H=np.where(k,h,0)*hs;H=nd.gaussian_filter(H,.8);mesh(s,x,y,H,e,{'cav':cavity(h,m)},metal(*mat,rough));catcher(s,40);s.render.filepath=out;bpy.ops.render.render(write_still=True)

def glass(col):
    m=bpy.data.materials.new('g');m.use_nodes=True;b=m.node_tree.nodes['Principled BSDF'];b.inputs['Base Color'].default_value=(*col,1);b.inputs['Roughness'].default_value=.05;b.inputs['Coat Weight'].default_value=1;b.inputs['IOR'].default_value=1.75;b.inputs['Subsurface Weight'].default_value=.6;b.inputs['Subsurface Radius'].default_value=(1,.6,.5);return m
def gem(name,col,px):
    X,Y=hf.X,hf.Y;R=np.hypot((X-50)/1.,(Y-50)/1.);A=np.arctan2(Y-50,X-50);s=scene(px,px,11.6,11.6,96);x=(X-50)/10;y=-(Y-50)/10
    h=np.where(R<44,2.5,0)*hf.bevel((R<44).astype(float),2);h=np.maximum(h,hf.torus(50,50,39,3.6,6));h=np.maximum(h,hf.beads([(50+39*math.cos(t),50+39*math.sin(t)) for t in np.arange(0,6.283,6.283/24)],4.3,8.5));w=(R>29)&(R<35);h=np.maximum(h,np.where(w,12*np.sqrt(np.clip(1-((R-31.5)/3.5)**2,0,1))*(1-.12*(np.abs(np.cos(10*A))<.25)),0))
    mesh(s,x,y,h*.105,(R<44),{'cav':cavity(h,(R<44)*1.)},metal(*BR,.2));g=np.where(R<31,5+20*np.sqrt(np.clip(1-(R/31.5)**2,0,1)),0);mesh(s,x,y,g*.105,R<31,{},glass(col));catcher(s,40);s.render.filepath=f'out/{name}.png';bpy.ops.render.render(write_still=True)
def strap(px):
    n=2000;mm=150;X,Y=np.meshgrid(np.linspace(0,100,n),np.linspace(0,7.5,mm));rng=np.random.default_rng(5);w=nd.gaussian_filter1d(rng.normal(size=(2,n)),60,axis=1)*2.2;d=np.minimum(Y-1-w[0],6.5+w[1]-Y);m=d>0;h=1.3*np.sqrt(np.clip(1-(1-np.clip(d/.5,0,1))**2,0,1));h+=nd.gaussian_filter(rng.normal(size=X.shape),(9,13))*3.2*m
    for x in(6,22,38,62,78,94): q=np.hypot(X-x,Y-3.75);h=np.maximum(h,np.where(q<1.9,1.2+1.7*np.clip(1-(q/1.9)**2,0,1)**.6,0))
    s=scene(px,int(px*.1),100,10,96);mesh(s,X-50,-(Y-3.75),h*1.0,m,{'cav':cavity(h,m*1.,7,1.4)},metal(*IR,.42));catcher(s,200);s.render.filepath='out/strap.png'
    for o in s.objects:
        if o.type=='LIGHT': o.location*=2.2;o.data.energy*=16;o.data.size*=2.6
    bpy.ops.render.render(write_still=True)
def leather(px=1400,py=1090):
    rng=np.random.default_rng(11);nx,ny=px+80,py+80;P=rng.random((26000,2))*[ny,nx];from scipy.spatial import cKDTree;yy,xx=np.mgrid[0:ny,0:nx];wx=nd.gaussian_filter(rng.normal(size=(ny,nx)),14)*90;wy=nd.gaussian_filter(rng.normal(size=(ny,nx)),14)*90;d,_=cKDTree(P).query(np.c_[(yy+wy).ravel(),(xx+wx).ravel()],k=2,workers=-1);g=(d[:,1]-d[:,0]).reshape(ny,nx);h=np.clip(g/3.2,0,1)**.6;h=nd.gaussian_filter(h,.8)
    big=nd.gaussian_filter(rng.normal(size=(ny,nx)),45);big/=big.std();mid=nd.gaussian_filter(rng.normal(size=(ny,nx)),(5,13));mid/=mid.std();amp=.55+.45/(1+np.exp(-2*big));Z=(h*amp*.030+big*.02+mid*.006)
    s=scene(px,py,px/100,py/100,48);m=bpy.data.materials.new('l');m.use_nodes=True;nt=m.node_tree;b=nt.nodes['Principled BSDF'];at=nt.nodes.new('ShaderNodeAttribute');at.attribute_name='t';r=nt.nodes.new('ShaderNodeValToRGB');r.color_ramp.elements[0].color=(.16,.16,.16,1);r.color_ramp.elements[1].color=(.58,.58,.58,1);nt.links.new(at.outputs['Fac'],r.inputs[0]);nt.links.new(r.outputs[0],b.inputs['Base Color']);b.inputs['Roughness'].default_value=.46
    t=np.clip(.5+.16*big+.22*(h-.5),0,1);mesh(s,(xx-nx/2)/100,-(yy-ny/2)/100,Z,np.ones_like(Z,bool),{'t':t},m)
    for o in s.objects:
        if o.type=='LIGHT': o.location*=1.5;o.data.energy*=2.6;o.data.size*=1.5
    s.render.filepath='out/hide.png';bpy.ops.render.render(write_still=True)
if __name__=='__main__':
    for k in sys.argv[1:]:
        if k=='ruby':gem(k,(.42,.008,.02),240)
        elif k=='sapph':gem(k,(.01,.04,.36),240)
        elif k=='emer':gem(k,(.01,.22,.07),240)
        elif k=='strap':strap(1500)
        elif k=='leather':leather()
        elif k in('corner_b','corner_c','corner_d'):
            def f(k=k):
                m,h=hf.corner();fx=k in('corner_b','corner_d');fy=k in('corner_c','corner_d');g=lambda a:(a[:,::-1] if fx else a)[::-1] if fy else (a[:,::-1] if fx else a);return g(m).copy(),g(h).copy()
            fit(k,f,f'out/{k}.png',640,110)
        elif k=='nail':fit(k,hf.nail,'out/nail.png',200,96,IR,.42)
        else:fit(k,getattr(hf,k),f'out/{k}.png',{'center':760}.get(k,640),110)
