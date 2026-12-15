from illum import *
for n,h in(('land',840),('square',1080),('tall',1388)): border(1080,h,'full',1.5,{'land':4,'square':9,'tall':6}[n]).save(f'img/ill-{n}.webp',quality=80,method=6)
for n,h in(('land',840),('tall',1388)): border(104,h,'side',1.5,7,M=(84,0,0,0)).save(f'img/ills-{n}.webp',quality=80,method=6)
# painted initial: burnished gold field, color frame, leaves in the corners
p=Pg(240,240,2);c=p.c;r=random.Random(3)
for i,(x,y,w,h,pl) in enumerate(((8,8,112,10,BLU),(120,8,112,10,ROS),(222,8,10,112,ROS),(222,120,10,112,BLU),(120,222,112,10,BLU),(8,222,112,10,ROS),(8,120,10,112,ROS),(8,8,10,112,BLU))):
    c.rectangle(x,y,w,h);c.set_source_rgb(*pl[1]);c.fill()
    for k in range(18): q=(k+.5)/18;c.new_path();c.arc(x+w*q if w>h else x+5,y+5 if w>h else y+h*q,1.1 if k%3 else 1.7,0,7);c.set_source_rgba(1,1,.95,.9);c.fill()
for o in(7,18.5): c.rectangle(o,o,240-2*o,240-2*o);c.set_source_rgb(.12,.07,.04);c.set_line_width(1.3);c.stroke()
p.g.rectangle(19,19,202,202);p.g.set_source_rgba(0,0,0,1);p.g.fill()
for x,y,a,t,q,z in((32,212,-1.35,.9,BLU,ROS),(208,30,1.75,.9,ROS,GRN),(34,34,.15,-.8,GRN,ORG),(206,208,3.3,-.8,ORG,BLU)): p.leaf(x,y,a,118,17,t,q,z,8,2.2,.3);p.ball(x,y,5)
p.finish(5).resize((480,480)).save('img/ini.webp',quality=82,method=6)
