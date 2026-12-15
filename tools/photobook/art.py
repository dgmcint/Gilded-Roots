import math,random
from playwright.sync_api import sync_playwright
random.seed(4)
W,H=1650,1275
def wrap(w,h,body,defs='',bl=1.1):
    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><defs>{defs}
<filter id="b" x="-5%" y="-5%" width="110%" height="110%"><feGaussianBlur stdDeviation="{bl}"/></filter><filter id="b6"><feGaussianBlur stdDeviation="7"/></filter><filter id="b30"><feGaussianBlur stdDeviation="30"/></filter>
<filter id="g"><feTurbulence type="fractalNoise" baseFrequency=".75" numOctaves="3" seed="3"/><feColorMatrix values="0 0 0 0 .5  0 0 0 0 .5  0 0 0 0 .5  0 1.6 0 0 -.62"/></filter>
<filter id="g2"><feTurbulence type="fractalNoise" baseFrequency=".006 .02" numOctaves="4" seed="9"/><feColorMatrix values="0 0 0 0 1  0 0 0 0 1  0 0 0 0 1  0 1.5 0 0 -.6"/></filter>
<radialGradient id="v" r=".78"><stop offset=".55" stop-opacity="0"/><stop offset="1" stop-opacity=".55"/></radialGradient></defs>
<g filter="url(#b)">{body}</g><rect width="{w}" height="{h}" fill="url(#v)"/><rect width="{w}" height="{h}" filter="url(#g)" opacity=".3" style="mix-blend-mode:overlay"/></svg>'''
def lg(i,a,b,x2=0,y2=1): return f'<linearGradient id="{i}" x2="{x2}" y2="{y2}"><stop stop-color="{a}"/><stop offset="1" stop-color="{b}"/></linearGradient>'
def ridge(y,amp,c,seed,step=30,w=W,h=H):
    r=random.Random(seed);p=[(r.uniform(.002,.006),r.uniform(0,6),r.uniform(.3,1)) for _ in range(5)]
    pts=' '.join(f'{x},{y-amp*sum(a*math.sin(x*f+s) for f,s,a in p)/2+r.uniform(-3,3):.0f}' for x in range(0,w+step,step))
    return f'<polygon points="0,{h} {pts} {w},{h}" fill="{c}"/>'
def man(x,y,s,c='#17181a'): return f'<g transform="translate({x} {y}) scale({s})" fill="{c}"><path d="M-15-92q-22 4-25 30l-5 38 10 2 5-28 2 50 2 62h13l6-60 6 60h13l2-62 2-50 5 28 10-2-5-38q-3-26-25-30z"/><ellipse cy="-108" rx="11" ry="14"/><path d="M-21-113h42l-9-5-2-13h-20l-2 13z"/></g>'
def woman(x,y,s,c='#1d1e20',veil=''): return f'<g transform="translate({x} {y}) scale({s})">{veil}<path fill="{c}" d="M-11-88q-16 4-18 26l-4 34 8 2 8-26-2 22-19 92h76l-19-92-2-22 8 26 8-2-4-34q-2-22-18-26z"/><ellipse cy="-102" rx="10" ry="13" fill="{c}"/><circle cx="-5" cy="-112" r="9" fill="{c}"/></g>'
A={}
# farm
rows=''
for i in range(-34,35):
    rows+=f'<polygon points="{900+i*13},735 {900+i*13+5},735 {900+i*118+46},1290 {900+i*118},1290" fill="{"#34362f" if i%1==0 else "#777"}" opacity=".8"/>'
leaf=''
for k in range(1500):
    t=random.random()**.6; yy=742+t*540; i=random.randint(-34,34); xx=900+i*(13+105*(yy-735)/555)+random.uniform(-6,30)*t; leaf+=f'<ellipse cx="{xx:.0f}" cy="{yy:.0f}" rx="{3+17*t:.0f}" ry="{2+7*t:.0f}" fill="{random.choice(["#4c4f46","#23251f","#8b8d82","#62655b"])}"/>'
house='''<g><polygon points="300,735 300,610 520,610 520,735" fill="#cfccc2"/><polygon points="520,735 520,610 600,620 600,735" fill="#85827a"/><polygon points="280,614 410,522 520,612" fill="#cfccc2"/><polygon points="268,618 410,512 545,530 622,622 520,612 410,526" fill="#3b3a38"/><rect x="455" y="500" width="24" height="52" fill="#55524c"/><g fill="#2c2c2b"><rect x="330" y="640" width="32" height="46"/><rect x="455" y="640" width="32" height="46"/><rect x="390" y="650" width="38" height="85"/><rect x="396" y="560" width="26" height="32"/><rect x="548" y="645" width="22" height="42"/></g><path d="M285 735v-95h250v10H295v85z" fill="#6b6861"/></g>
<g><polygon points="1010,735 1010,600 1080,530 1150,600 1150,735" fill="#4a4946"/><polygon points="1150,735 1150,600 1330,612 1330,735" fill="#2d2d2c"/><polygon points="1000,604 1080,520 1270,540 1345,618 1150,600 1080,534" fill="#77746c"/><rect x="1050" y="650" width="60" height="85" fill="#1b1b1b"/></g>
<g stroke="#2e2e2d" stroke-width="5" fill="none"><path d="M735 735L760 440L785 735M745 620h30M751 540h18M742 660l38-40M748 580l28-38"/></g><g transform="translate(760 432)" fill="#3a3a39">'''+''.join(f'<path transform="rotate({a})" d="M-3-8L-10-50h20L3-8z"/>' for a in range(0,360,30))+'''<path d="M5-2h58l14-14v32l-14-14H5z"/></g>'''
clouds=''.join(f'<ellipse cx="{random.randint(0,W)}" cy="{random.randint(60,430)}" rx="{random.randint(120,340)}" ry="{random.randint(8,30)}" fill="#f4f2ea" opacity=".{random.randint(2,6)}"/>' for _ in range(26))
fence=''.join(f'<path d="M{x} {800+abs(x-900)*.05:.0f}v-62" stroke="#1e1e1e" stroke-width="8"/>' for x in range(1180,1650,75))+'<path d="M1180 765L1650 790M1180 785L1650 812" stroke="#1e1e1e" stroke-width="3"/>'
A['farm']=wrap(W,H,f'<rect width="{W}" height="{H}" fill="url(#s)"/><rect width="{W}" height="620" filter="url(#g2)" opacity=".5"/><g filter="url(#b6)">{clouds}</g>'+ridge(610,60,'#a9a8a1',2)+ridge(665,40,'#85847d',5)+ridge(716,14,'#605f59',8)+f'<rect y="730" width="{W}" height="560" fill="url(#f)"/>{rows}{leaf}{house}<g fill="#2a2b28">'+''.join(f'<ellipse cx="{x}" cy="{650-h/2}" rx="17" ry="{h/2+85}"/>' for x,h in((170,150),(205,190),(240,165),(132,120)))+'</g>'+man(905,862,1.15)+woman(975,866,1.12,'#e9e6dc')+fence,lg('s','#8d8c87','#eae7dc')+lg('f','#96968a','#5b5d51'))
# wedding: dark church door
A['wedding']=wrap(1500,1150,f'''<rect width="1500" height="1150" fill="#161616"/><path d="M470 1150V470q0-280 280-360 280 80 280 360v680z" fill="url(#d)"/><g filter="url(#b6)"><path d="M470 830q120-60 280-20t280-30v370H470z" fill="#a9a79e"/><ellipse cx="560" cy="640" rx="120" ry="150" fill="#b9b7ae"/><ellipse cx="980" cy="600" rx="110" ry="180" fill="#c2c0b6"/><path d="M690 1150l40-330h50l60 330z" fill="#e6e3d8"/></g>
<path d="M450 1150V470q0-296 300-382 300 86 300 382v680" fill="none" stroke="#3a3936" stroke-width="30"/><path d="M420 1150V465q0-320 330-412 330 92 330 412v685" fill="none" stroke="#242321" stroke-width="22"/><polygon points="470,1150 1030,1150 1250,1150 250,1150" fill="#777"/><path d="M430 1060h640l120 90H310z" fill="#5d5b55"/><path d="M430 1060h640" stroke="#908d84" stroke-width="5"/>
{man(690,975,3.1,'#141415')}{woman(845,985,2.95,'#f1eee4','<path d="M-12-118q20-12 26 12l14 60 20 110h-70z" fill="#fff" opacity=".75"/>')}<path d="M748 780q40 40 60 8" stroke="#141415" stroke-width="22" fill="none"/><g fill="#8f8c82">{''.join(f'<circle cx="{790+random.randint(-26,26)}" cy="{800+random.randint(-22,24)}" r="{random.randint(6,12)}"/>' for _ in range(24))}</g>''',lg('d','#f3f0e6','#d2cfc4'),1.4)
# canal, portrait
pw,ph=1100,1400
pop=''.join(f'<ellipse cx="{x}" cy="{700-h/2:.0f}" rx="{r}" ry="{h/2:.0f}" fill="{c}"/><ellipse cx="{x}" cy="{730+h*.42:.0f}" rx="{r}" ry="{h*.42:.0f}" fill="{c}" opacity=".5" filter="url(#b6)"/>' for x,h,r,c in((60,620,70,'#262725'),(190,500,52,'#31322f'),(290,400,40,'#3e3f3b'),(365,320,30,'#4b4c47'),(425,250,24,'#5a5b55'),(470,190,17,'#6b6b65'),(505,145,13,'#7b7b74')))
A['canal']=wrap(pw,ph,f'<rect width="{pw}" height="{ph}" fill="url(#s)"/>'+ridge(690,40,'#9c9a93',4,w=pw,h=ph)+f'<rect y="705" width="{pw}" height="700" fill="url(#w)"/>{pop}<path d="M560 705L1100 1120V700H560z" fill="#7a796c"/><path d="M560 705L1100 1120v60L545 712z" fill="#3d3d37"/><path d="M0 705h520L0 900z" fill="#55564d"/><g fill="#eee" opacity=".35">'+''.join(f'<rect x="{random.randint(100,900)}" y="{random.randint(760,1390)}" width="{random.randint(30,190)}" height="3"/>' for _ in range(55))+'</g>'+''.join(f'<g transform="translate({x} {y}) scale({s})"><path d="M-40 120V10q0-22 20-34v-26h40v26q20 12 20 34v110z" fill="url(#c)"/><ellipse cy="-52" rx="28" ry="9" fill="#d8d5ca"/><path d="M-40 30h80M-40 100h80" stroke="#444" stroke-width="4"/><ellipse cx="30" cy="122" rx="80" ry="8" fill="#222" opacity=".4"/></g>' for x,y,s in((845,800,.95),(960,850,1.15)))+man(740,770,.95),lg('s','#b9b7ae','#f0ede2')+lg('w','#d2cfc4','#4e4e4a')+'<linearGradient id="c"><stop stop-color="#e2dfd4"/><stop offset=".5" stop-color="#99968c"/><stop offset="1" stop-color="#4b4a46"/></linearGradient>')
# ledger
r=random.Random(6);scr=''
def hand(x,y,n):
    d=f'M{x} {y}'
    for _ in range(n): d+=f'q{r.randint(3,7)} {-r.randint(6,20)} {r.randint(7,11)} {r.randint(-2,2)}t{r.randint(5,9)} {r.randint(-1,1)}'
    return f'<path d="{d}" fill="none" stroke="#34332f" stroke-width="2.6" stroke-linecap="round"/>'
for pg in(130,860):
    for i in range(17):
        y=190+i*52
        scr+=f'<path d="M{pg} {y+6}h600" stroke="#9b988d" stroke-width="1.6"/>'
        if not(pg==860 and 3<i<15): scr+=hand(pg+80,y,r.randint(10,20))+hand(pg+20,y,2)+hand(pg+470,y,2)+hand(pg+545,y,2)
    for x in(62,450,525): scr+=f'<path d="M{pg+x} 120v930" stroke="#7d7a70" stroke-width="2"/>'
def fl(x,y,s): return f'<g transform="translate({x} {y}) scale({s})">'+''.join(f'<path transform="rotate({a})" d="M0 0q-24-34-10-74 10-12 20 0Q24-34 0 0" fill="#77746b" stroke="#4e4c46" stroke-width="2"/>' for a in range(0,360,40))+'<circle r="17" fill="#33322e"/></g>'
A['ledger']=wrap(1600,1200,f'''<rect width="1600" height="1200" fill="#4b4843"/>{''.join(f'<path d="M0 {y}q800 {r.randint(-30,30)} 1600 0" stroke="#3a3834" stroke-width="{r.randint(2,9)}" fill="none"/>' for y in range(0,1200,26))}<rect x="90" y="90" width="1450" height="1050" fill="#1c1b19" opacity=".55" filter="url(#b30)"/><rect x="70" y="60" width="1460" height="1050" rx="8" fill="#2b2a27"/><path d="M90 80h690q20 0 20 24v990q0-18-20-18H90z" fill="url(#l)"/><path d="M1510 80H820q-20 0-20 24v990q0-18 20-18h690z" fill="url(#m)"/>{scr}<g><path d="M1150 900Q1130 640 1190 470M1148 760q70-30 100-110M1144 690q-70-20-90-90" stroke="#55534c" stroke-width="7" fill="none"/><path d="M1150 800q-100-10-130-80 100-10 130 80M1146 850q90 0 130-70-100-20-130 70" fill="#6d6b62"/>{fl(1195,450,1.5)}{fl(1256,635,1)}{fl(1050,590,.9)}</g>''','<linearGradient id="l"><stop stop-color="#dedacd"/><stop offset=".85" stop-color="#ece8db"/><stop offset="1" stop-color="#97948a"/></linearGradient><linearGradient id="m"><stop stop-color="#8f8c82"/><stop offset=".14" stop-color="#ece8db"/><stop offset="1" stop-color="#d8d4c7"/></linearGradient>',.9)
# road to Oregon
def fir(x,y,h,c): return f'<path fill="{c}" d="M{x} {y-h}'+''.join(f'l{h*.07+i*h*.012:.0f} {h*.16:.0f}h-{h*.035:.0f}' for i in range(6))+f'V{y}H{x-h*.2:.0f}'+f'L{x} {y-h}z"/><path fill="{c}" d="M{x} {y-h}L{x-h*.24:.0f} {y}H{x+h*.24:.0f}z"/>'
firs=''.join(fir(x,760+abs(x-800)*.16,random.randint(260,420)+abs(x-800)*.5,c) for c,xs in(('#73746d',range(420,1240,62)),('#4a4b46',list(range(0,520,88))+list(range(1120,1650,88))),('#232422',list(range(-40,330,120))+list(range(1330,1700,120)))) for x in xs)
A['road']=wrap(W,H,f'<rect width="{W}" height="{H}" fill="url(#s)"/><g filter="url(#b6)">{ridge(560,130,"#b5b3ab",3)}</g>{firs}<rect y="750" width="{W}" height="530" fill="#6f7065"/><path d="M790 750h40L1420 1280H160z" fill="url(#r)"/><g fill="#eceadf"><polygon points="806,790 812,790 814,830 803,830"/><polygon points="802,870 815,870 820,950 798,950"/><polygon points="795,1010 821,1010 832,1180 784,1180"/></g><g transform="translate(960 905) scale(1.25)"><ellipse cy="72" rx="150" ry="14" fill="#1a1a1a" opacity=".5"/><path d="M-128 52V6q2-26 30-30l22-4 20-44q4-12 20-12h72q16 0 20 12l20 44 22 4q28 4 30 30v46z" fill="#2a2a2a"/><path d="M-50-30l14-34q2-8 12-8h48q10 0 12 8l14 34z" fill="#c8c6bc"/><rect x="-110" y="52" width="46" height="26" rx="8" fill="#0f0f0f"/><rect x="64" y="52" width="46" height="26" rx="8" fill="#0f0f0f"/><circle cx="-98" cy="10" r="11" fill="#9b9a92"/><circle cx="98" cy="10" r="11" fill="#9b9a92"/><rect x="-128" y="34" width="256" height="10" fill="#b9b7ad"/><rect x="-60" y="-112" width="120" height="30" rx="4" fill="#4d4b46"/><rect x="-30" y="14" width="60" height="14" fill="#dedbd0"/></g>',lg('s','#a3a29b','#efece1')+lg('r','#a9a79e','#5c5b56'))
# silhouettes
def sil(body,bg=('#f2efe5','#cfccc0')): 
    return wrap(960,1200,f'<rect width="960" height="1200" fill="url(#s)"/><g transform="translate(96 60) scale(2.55 2.72)">{body}</g>',lg('s',*bg),.8)
face='C226 118 229 128 226 140C225 147 227 150 232 158C238 168 246 174 246 179C246 184 236 185 231 187C230 190 236 193 237 197C237 201 231 202 230 204C234 206 236 209 234 213C231 217 228 218 229 224C232 232 230 243 220 249C208 254 194 252 186 256'
coat='C186 272 189 284 196 292C226 302 262 318 276 350C284 372 286 400 287 430H18C18 396 24 350 44 328C64 308 92 302 106 288C112 276 110 262 104 248'
A['thomas']=sil(f'<path d="M104 248C84 222 76 188 82 150C88 108 118 74 158 70C188 67 212 80 222 104{face}{coat}z" fill="#141415"/><path d="M92 190C70 150 78 96 112 72C146 48 206 52 226 88C214 96 196 92 180 102C170 118 172 140 164 158C150 160 148 176 152 190C130 204 104 206 92 190z" fill="#1d1d1e"/><path d="M188 262L210 296L196 318L168 276z" fill="#e9e6db"/><path d="M196 296l26 10-4 18-20-8-14 16-6-22z" fill="#2e2e2f"/>')
A['margaret']=sil(f'<path d="M108 248C90 224 82 190 88 152C94 110 122 78 160 74C190 72 212 84 222 106{face}C186 276 188 288 194 298C222 306 250 320 264 350C272 372 276 400 277 430H34C34 398 38 352 56 332C74 314 100 308 110 290C114 276 112 262 108 248z" fill="#141415"/><path d="M100 196C60 206 34 176 48 146C40 118 70 100 92 108C112 62 180 46 218 80C232 92 228 108 214 108C190 112 180 132 168 154C150 176 130 196 100 196z" fill="#1b1b1c"/><path d="M110 284Q150 306 194 290Q200 306 190 318Q150 330 108 312z" fill="#e9e6db"/><circle cx="176" cy="318" r="8" fill="#8a877d"/>')
A['walter']=sil(f'<path d="M104 248C84 222 78 188 84 150C90 110 118 76 158 72C188 69 212 82 222 104{face}{coat}z" fill="#141415"/><path d="M74 128C92 70 160 40 236 62C242 76 240 92 234 102C186 96 130 108 78 140z" fill="#2c2d2c"/><path d="M78 140C130 108 186 96 234 102" stroke="#77756c" stroke-width="3" fill="none"/><path d="M106 284C130 300 170 300 194 288L204 304C170 322 126 320 98 302z" fill="#3a3b39"/><circle cx="196" cy="326" r="5" fill="#a8a59a"/>',('#e4e2d9','#a9a79e'))
with sync_playwright() as p:
    b=p.chromium.launch();pg=b.new_page(viewport={'width':1700,'height':1450})
    for k,s in A.items():
        pg.set_content('<body style="margin:0;background:#000">'+s);pg.locator('svg').screenshot(path=f'img/{k}.jpg',type='jpeg',quality=72)
