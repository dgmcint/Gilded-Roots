# repeating bands and cloths for the world styles; all drawn here, no outside artwork
from urllib.parse import quote
import math
T={}
def t(k,w,h,b,v=True):
    T[k]=(w,h,b)
    if v: T[k+'v']=(h,w,f'<g transform="translate({h} 0) rotate(90)">{b}</g>')
def two(d,c,o,a,b): return f'<path d="{d}" fill="none" stroke="{o}" stroke-width="{a}"/><path d="{d}" fill="none" stroke="{c}" stroke-width="{b}"/>'
a1,a2,b='M0 8C20 8 20 32 40 32','M39 32C60 32 60 8 80 8','M-1 32C20 32 20 8 40 8S60 32 81 32'
t('vik',80,40,two(a1,'#a8321f','#2a1a10',11,7)+two(b,'#e9d9b4','#2a1a10',11,7)+''.join(f'<circle cx="{x}" cy="20" r="11" fill="none" stroke="#2a1a10" stroke-width="7"/><circle cx="{x}" cy="20" r="11" fill="none" stroke="#c79a3c" stroke-width="4"/>' for x in(20,60))+two(a2,'#a8321f','#2a1a10',11,7))
t('civ',48,22,'<path d="M0 2H48M0 20H48" stroke="#241f1a" stroke-width="3"/><path d="M0 6H48M0 16H48" stroke="#241f1a" stroke-width="1"/><path d="M24 7l7 4-7 4-7-4z" fill="#241f1a"/><circle cx="0" cy="11" r="2.2" fill="#241f1a"/><circle cx="48" cy="11" r="2.2" fill="#241f1a"/>')
def sei(bg,ln,w=1.6):
    s=f'<rect width="60" height="30" fill="{bg}"/>'
    for i,y in enumerate((0,15,30,45,60)):
        for x in ((0,60) if i%2==0 else (-30,30,90)):
            for r in (30,22,14,6): s+=f'<circle cx="{x}" cy="{y}" r="{r}" fill="{bg}" stroke="{ln}" stroke-width="{w}"/>'
    return s
t('edo',60,30,sei('#f6efdd','#6d87a3'),0);t('edoc',60,30,sei('#22385c','#2f4a74'),0)
t('min',44,44,'<path d="M2 40V4H40V34H10V12H32V26H18V20" fill="none" stroke="#8c2f22" stroke-width="3"/><path d="M0 40H44" stroke="#8c2f22" stroke-width="3"/>')
def fl(x,y,r,c,m,n=5): return ''.join(f'<circle cx="{x+r*math.cos(i*2*math.pi/n-1.57):.1f}" cy="{y+r*math.sin(i*2*math.pi/n-1.57):.1f}" r="{r*.62:.1f}" fill="{c}"/>' for i in range(n))+f'<circle cx="{x}" cy="{y}" r="{r*.5:.1f}" fill="{m}"/>'
t('per',120,60,'<rect width="120" height="60" fill="#173b7a"/><path d="M0 3H120M0 57H120" stroke="#d9aa45" stroke-width="4"/><path d="M0 30C20 4 40 4 60 30S100 56 120 30" fill="none" stroke="#d9aa45" stroke-width="3"/><path d="M0 30C20 56 40 56 60 30S100 4 120 30" fill="none" stroke="#d9aa45" stroke-width="1.6"/>'+fl(30,30,7,'#f3e6c8','#b5372a',6)+fl(90,30,7,'#d8695a','#f3e6c8',6)+'<path d="M60 18q7 12 0 24q-7-12 0-24zM0 18q7 12 0 24q-7-12 0-24zM120 18q7 12 0 24q-7-12 0-24z" fill="#4fa39a" stroke="#d9aa45"/>')
def plant(x,c,m,h=0): return f'<path d="M{x} 108C{x-3} 80 {x+4} 60 {x} {38+h}" fill="none" stroke="#4e7346" stroke-width="3"/><path d="M{x} 100C{x-26} 92 {x-26} 70 {x-20} 60C{x-12} 74 {x-4} 84 {x} 100zM{x} 92C{x+24} 84 {x+24} 64 {x+19} 54C{x+10} 68 {x+4} 78 {x} 92z" fill="#6b9160"/><path d="M{x} {38+h}C{x-24} {34+h} {x-18} {10+h} {x-9} {8+h}C{x-6} {14+h} {x-2} {12+h} {x} {4+h}C{x+2} {12+h} {x+6} {14+h} {x+9} {8+h}C{x+18} {10+h} {x+24} {34+h} {x} {38+h}z" fill="{c}" stroke="{m}" stroke-width="1.5"/><path d="M{x} {34+h}V{16+h}M{x-5} {32+h}L{x-9} {17+h}M{x+5} {32+h}L{x+9} {17+h}" stroke="{m}" stroke-width="1.3"/>'
t('mug',160,112,plant(40,'#c8473b','#8a2219')+plant(120,'#e08aa0','#9c3552',10),0)
t('mugc',160,112,'<rect width="160" height="112" fill="#181210"/>'+plant(40,'#d9a441','#7a4d12')+plant(120,'#c8473b','#e9c877',10),0)
e1,e2,e3='M0 10L20 30L40 10','M39 10L60 30L80 10','M-1 30L20 10L40 30L60 10L81 30'
t('eth',80,40,'<rect width="80" height="40" fill="#f1e2bb"/>'+''.join(f'<path d="M{x} 13l7 7-7 7-7-7z" fill="{c}"/>' for x,c in((0,'#2f6b4a'),(40,'#2c4f86'),(80,'#2f6b4a')))+two(e1,'#b5301f','#2a1a10',10,6.5)+two(e3,'#dba52c','#2a1a10',10,6.5)+two(e2,'#b5301f','#2a1a10',10,6.5)+'<path d="M0 1.5H80M0 38.5H80" stroke="#2a1a10" stroke-width="3"/>')
def ken(cols):
    g,k,r,n=cols;s=f'<rect width="72" height="288" fill="{g}"/>';R=lambda x,y,w,h,c:f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{c}"/>'
    for i in range(9): s+=R(0,i*8,72,4,k if i%3 else r)
    for i in range(6):
        w=12*(i+1) if i<3 else 12*(6-i);s+=R(36-w,72+i*12,w*2,12,n)+R(36-w/2,72+i*12,w,12,r)
    for y in range(4):
        for x in range(6): s+=R(x*12,144+y*18,12,18,[k,g,r][(x+y)%3])
    for i in range(6):
        w=12*(i+1) if i<3 else 12*(6-i);s+=R(0,216+i*12,36-w+12,12,k)+R(36+w-12,216+i*12,36-w+12,12,k)
    return s+R(30,240,12,24,r)+f'<path d="M1 0V288M71 0V288" stroke="#1a120a" stroke-width="2"/>'
t('ken',72,288,ken(('#e2a52a','#1b1712','#a8301f','#2c6b3c')),0)
t('kenc',144,288,ken(('#e2a52a','#1b1712','#a8301f','#2c6b3c'))+f'<g transform="translate(72 -144)">{ken(("#e2a52a","#1b1712","#a8301f","#2c6b3c"))}</g><g transform="translate(72 144)">{ken(("#e2a52a","#1b1712","#a8301f","#2c6b3c"))}</g>',0)
t('tal',120,120,'<rect width="120" height="120" fill="#fbf7ea"/>'+''.join(f'<g transform="rotate({r} 60 60)"><path d="M60 54C44 40 44 22 60 12C76 22 76 40 60 54z" fill="#1f4c9a"/><path d="M60 46C53 38 53 28 60 22C67 28 67 38 60 46z" fill="#e0a52c"/><path d="M0 0H34A34 34 0 0 1 0 34z" fill="#1f4c9a"/><path d="M0 0H22A22 22 0 0 1 0 22z" fill="#fbf7ea"/><path d="M0 0H12A12 12 0 0 1 0 12z" fill="#c2532d"/><path d="M42 42L30 30" stroke="#1f4c9a" stroke-width="5" stroke-linecap="round"/></g>' for r in(0,90,180,270))+'<circle cx="60" cy="60" r="7" fill="#c2532d"/><path d="M.5 0V120M0 .5H120" stroke="#c9c2ac"/>',0)
css=':root{'+''.join(f'--w-{k}:url("data:image/svg+xml,{quote(f"""<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">{b}</svg>""",safe=" =:/,;()<>")}");'.replace('<','%3C').replace('>','%3E') for k,(w,h,b) in T.items())+'}\n'
