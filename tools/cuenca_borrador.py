# Borrador con el que se trazó a mano assets/mundo/cuenca.txt (ticket 063). El mapa vigente es el .txt: este
# script solo documenta las formas de partida (elipses de los lagos, sierras, volcanes); no se corre en el juego.
import math
W=H=64
g=[['.' for _ in range(W)] for _ in range(H)]
def ell(cx,cy,rx,ry,c,only=None):
    for y in range(H):
        for x in range(W):
            if ((x+0.5-cx)/rx)**2+((y+0.5-cy)/ry)**2<=1 and (only is None or g[y][x] in only):
                g[y][x]=c
def rect(x0,y0,x1,y1,c,only=None):
    for y in range(max(0,y0),min(H,y1)):
        for x in range(max(0,x0),min(W,x1)):
            if only is None or g[y][x] in only: g[y][x]=c
# sierras
for y in range(H):
    for x in range(W):
        if x<=7 or y>=51 or x>=52: g[y][x]='^'
        elif x<=10 or y>=48 or x>=49: g[y][x]='n'
# norte abierto hacia lo árido (llano alto) en la esquina norte
rect(14,0,46,3,'n')
# sierra de Guadalupe
ell(29,23,5,2.6,'n'); ell(29,23,2.5,1.3,'^')
# Chapultepec
ell(24,31.5,1.0,1.0,'n')
# lagos
ell(28,6.5,4.5,2,'=')                 # Zumpango
ell(36,11.5,8.5,3.8,'=')              # Xaltocan
ell(37,27,7,10.5,'~')               # Texcoco
ell(30,31,5.2,4.6,'-')                # laguna de México (bahía oeste)
rect(33,14,38,17,'=')                 # paso Xaltocan-Texcoco (somero)
ell(27,40,6.5,2.2,'-')                # Xochimilco
ell(39.5,42,6.5,2.6,'-')              # Chalco
# península de Iztapalapa / cerro de la Estrella
ell(34,37.5,5,2.2,'.'); ell(34,38,1.8,1.2,'n')
rect(32,40,34,44,'.')                 # dique de Cuitláhuac (tierra)
# islas
ell(27.6,30,1.6,2.0,'o')            # Tenochtitlan-Tlatelolco
ell(35.5,11.5,1.2,1,'o')              # Xaltocan
ell(36.5,43,0.9,0.8,'o')              # Mixquic
ell(39,26,0.8,0.8,'o')                # Tepetzinco (peñón)
# salitre en la orilla este y sur de Texcoco
for y in range(H):
    for x in range(W):
        if g[y][x]=='.' and any(0<=x+dx<W and 0<=y+dy<H and g[y+dy][x+dx]=='~' for dx in (-2,-1,0,1,2) for dy in (-2,-1,0,1,2)) and x>=40:
            g[y][x]=':'
# volcanes y alta montaña
ell(58,57,4.5,4.5,'A'); ell(58.5,45,3.5,5,'A'); ell(56,30,2.5,2.5,'A')
rect(56,50,61,53,'^')                 # paso de Cortés (sierra, más bajo que los volcanes)
# borde libre
for y in range(H):
    for x in range(W):
        if x<2 or y<2 or x>=W-2 or y>=H-2: g[y][x]='#'
open('cuenca.txt','w').write('\n'.join(''.join(r) for r in g)+'\n')
from PIL import Image
col={'#':(60,60,60),'^':(110,100,80),'n':(150,140,90),'A':(240,240,250),'.':(110,170,70),':':(200,190,140),'~':(60,110,140),'-':(70,170,190),'=':(110,170,150),'o':(230,200,120)}
im=Image.new('RGB',(W,H))
for y in range(H):
    for x in range(W): im.putpixel((x,y),col[g[y][x]])
im.resize((512,512),Image.NEAREST).save('cuenca.png')
print('\n'.join(''.join(r) for r in g))
