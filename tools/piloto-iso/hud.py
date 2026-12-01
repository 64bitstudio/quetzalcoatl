"""Maqueta de la interfaz encima del piloto isométrico (solo para revisar el estilo)."""
import math
import sys
from PIL import Image, ImageDraw, ImageFont

BASE = sys.argv[1]
OUT = sys.argv[2]
HERO_SCR = (864, 604)
TENOCH_SCR = (688, 572)
HERO_W = (138, 210)
TEMPLO_W = (110, 150)
TENOCH_W = (120, 214)
import os
FONT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "assets", "fonts", "Jersey10-Regular.ttf")

img = Image.open(BASE).convert("RGBA")
W, H = img.size
ov = Image.new("RGBA", img.size, (0, 0, 0, 0))
d = ImageDraw.Draw(ov)


def f(sz):
    return ImageFont.truetype(FONT, sz)


# paleta: obsidiana, jade, oro, almagre
OBS = (22, 20, 24, 215)
OBS2 = (40, 34, 36, 230)
JADE = (64, 178, 140, 255)
GOLD = (232, 192, 92, 255)
RED = (190, 48, 36, 255)
CREAM = (244, 232, 204, 255)
MUTED = (190, 176, 150, 255)


def panel(x0, y0, x1, y1, r=10):
    d.rounded_rectangle((x0 + 3, y0 + 4, x1 + 3, y1 + 4), r, fill=(0, 0, 0, 90))
    d.rounded_rectangle((x0, y0, x1, y1), r, fill=OBS, outline=GOLD, width=3)
    d.rounded_rectangle((x0 + 6, y0 + 6, x1 - 6, y1 - 6), max(r - 4, 2), outline=(232, 192, 92, 70), width=1)


def text(x, y, s, sz, col=CREAM, anchor="la", shadow=True):
    if shadow:
        d.text((x + 2, y + 2), s, font=f(sz), fill=(0, 0, 0, 200), anchor=anchor)
    d.text((x, y), s, font=f(sz), fill=col, anchor=anchor)


def bar(x, y, w, h, frac, col, label):
    d.rectangle((x, y, x + w, y + h), fill=(10, 8, 10, 230), outline=(0, 0, 0, 255), width=2)
    d.rectangle((x + 3, y + 3, x + 3 + int((w - 6) * frac), y + h - 3), fill=col)
    d.rectangle((x + 3, y + 3, x + 3 + int((w - 6) * frac), y + 3 + (h - 6) // 3), fill=tuple(min(255, c + 50) for c in col[:3]) + (255,))
    text(x + 8, y + h // 2, label, 22, CREAM, "lm")


# ---------- héroe (arriba a la izquierda) ----------
panel(24, 24, 520, 176)
por = img.crop((HERO_SCR[0] - 46, HERO_SCR[1] + 20, HERO_SCR[0] + 46, HERO_SCR[1] + 112)).resize((120, 120), Image.NEAREST)
mask = Image.new("L", (120, 120), 0)
ImageDraw.Draw(mask).ellipse((0, 0, 119, 119), fill=255)
d.ellipse((38, 38, 166, 166), fill=(64, 178, 140, 255))
ov.paste(por, (42, 42), mask)
d.ellipse((38, 38, 166, 166), outline=GOLD, width=4)
text(186, 40, "Ehécatl-Quetzalcóatl", 40, GOLD)
bar(186, 88, 310, 30, 0.78, (196, 54, 40, 255), "Vida 78/100")
bar(186, 126, 230, 26, 0.62, (52, 170, 170, 255), "Tonalli 37/60")
# cautivos/rango
d.polygon([(446, 128), (470, 116), (494, 128), (470, 152)], fill=RED, outline=GOLD)
text(470, 133, "1", 26, CREAM, "mm")

# grupo
for i, (name, col, frac) in enumerate([("Xólotl", (120, 90, 160, 255), 0.9), ("Sacerdote", (40, 40, 44, 255), 0.55)]):
    y = 194 + i * 62
    panel(24, y, 290, y + 52, 8)
    d.ellipse((34, y + 8, 70, y + 44), fill=col, outline=GOLD, width=2)
    text(82, y + 8, name, 24, CREAM)
    d.rectangle((82, y + 34, 270, y + 42), fill=(10, 8, 10, 230))
    d.rectangle((82, y + 34, 82 + int(188 * frac), y + 42), fill=(196, 54, 40, 255))

# ---------- banner de lugar (arriba al centro) ----------
cx = W // 2
d.rectangle((cx - 250, 30, cx + 250, 130), fill=(22, 20, 24, 170))
d.line((cx - 230, 36, cx + 230, 36), fill=GOLD, width=2)
d.line((cx - 230, 124, cx + 230, 124), fill=GOLD, width=2)
text(cx, 46, "MÉXICO-TENOCHTITLAN", 40, GOLD, "ma")
text(cx, 92, "El islote del nopal · cuenca de México", 24, MUTED, "ma")

# ---------- minimapa redondo (arriba a la derecha) ----------
mm = Image.open("minimapa.png").convert("RGB")
R = 140
mcx, mcy = W - 24 - R - 10, 24 + R + 10
mini = Image.new("RGBA", (2 * R, 2 * R), (0, 0, 0, 0))
mp = mini.load()
src = mm.load()
k = 1.35
for j in range(2 * R):
    for i in range(2 * R):
        dx, dy = i - R, j - R
        if dx * dx + dy * dy > R * R:
            continue
        wx = HERO_W[0] + (dx + dy) / math.sqrt(2) * k
        wy = HERO_W[1] + (dy - dx) / math.sqrt(2) * k
        if 0 <= wx < 360 and 0 <= wy < 360:
            c = src[int(wx), int(wy)]
            # niebla: lo lejano sin explorar
            dist = math.hypot(wx - HERO_W[0], wy - HERO_W[1])
            if dist > 150:
                g = (c[0] + c[1] + c[2]) // 3
                c = (int(g * 0.5 + 60), int(g * 0.45 + 50), int(g * 0.35 + 40))
            mp[i, j] = c + (255,)
        else:
            mp[i, j] = (70, 58, 44, 255)
d.ellipse((mcx - R - 14, mcy - R - 14, mcx + R + 14, mcy + R + 14), fill=(46, 40, 36, 240), outline=(0, 0, 0, 255), width=3)
ov.alpha_composite(mini, (mcx - R, mcy - R))
d.ellipse((mcx - R - 4, mcy - R - 4, mcx + R + 4, mcy + R + 4), outline=GOLD, width=5)


def to_mini(wx, wy):
    ex, ey = (wx - HERO_W[0]) / k, (wy - HERO_W[1]) / k
    return mcx + (ex - ey) / math.sqrt(2), mcy + (ex + ey) / math.sqrt(2)


# rumbos mexicas: oriente rojo, norte negro, poniente blanco, sur azul
for ang, col, lab in [(-90, (30, 30, 30, 255), "N"), (0, RED, "O"), (90, (60, 110, 200, 255), "S"), (180, (240, 240, 235, 255), "P")]:
    a = math.radians(ang)
    px, py = mcx + math.cos(a) * (R + 6), mcy + math.sin(a) * (R + 6)
    d.ellipse((px - 14, py - 14, px + 14, py + 14), fill=col, outline=GOLD, width=3)
    text(px, py + 1, lab, 22, CREAM if lab != "P" else (30, 30, 30, 255), "mm", shadow=lab != "P")
# marcador de misión (templo) y Tenoch
tx, ty = to_mini(*TEMPLO_W)
d.polygon([(tx, ty - 12), (tx + 10, ty), (tx, ty + 12), (tx - 10, ty)], fill=GOLD, outline=(0, 0, 0, 255))
nx, ny = to_mini(*TENOCH_W)
d.ellipse((nx - 6, ny - 6, nx + 6, ny + 6), fill=(250, 230, 120, 255), outline=(0, 0, 0, 255), width=2)
# héroe: flecha
d.polygon([(mcx, mcy - 12), (mcx + 9, mcy + 9), (mcx, mcy + 4), (mcx - 9, mcy + 9)], fill=CREAM, outline=(0, 0, 0, 255))

# ---------- reloj / calendario ----------
cy0 = mcy + R + 34
panel(mcx - 170, cy0, mcx + 170, cy0 + 112)
# arco del día con el sol
acx, acy, ar = mcx - 112, cy0 + 86, 44
d.arc((acx - ar, acy - ar, acx + ar, acy + ar), 180, 360, fill=MUTED, width=3)
sa = math.radians(180 + 180 * 0.42)
sx, sy = acx + math.cos(sa) * ar, acy + math.sin(sa) * ar
d.ellipse((sx - 10, sy - 10, sx + 10, sy + 10), fill=(255, 210, 80, 255), outline=(255, 245, 200, 255), width=2)
d.line((acx - ar - 6, acy, acx + ar + 6, acy), fill=MUTED, width=2)
text(mcx - 50, cy0 + 16, "4 Ehécatl", 34, GOLD)
text(mcx - 50, cy0 + 50, "Tóxcatl · 2 Calli (1325)", 22, CREAM)
text(mcx - 50, cy0 + 76, "Media mañana", 22, MUTED)

# ---------- rastreador de misiones ----------
qy = cy0 + 130
qx0 = W - 24 - 440
panel(qx0, qy, W - 24, qy + 214)
text(qx0 + 20, qy + 16, "La fundación", 34, GOLD)
text(W - 44, qy + 22, "Era I", 22, MUTED, "ra")
items = [
    (True, "Llega al islote del águila y el nopal"),
    (False, "Habla con Tenoch frente al templo"),
    (False, "Ofrenda en el brasero de Huitzilopochtli  0/1"),
]
for i, (done, s) in enumerate(items):
    y = qy + 66 + i * 40
    d.rectangle((qx0 + 20, y + 4, qx0 + 40, y + 24), outline=GOLD, width=2, fill=(30, 26, 28, 255))
    if done:
        d.line((qx0 + 23, y + 14, qx0 + 29, y + 21, qx0 + 38, y + 6), fill=JADE, width=4)
    text(qx0 + 52, y + 2, s, 24, MUTED if done else CREAM)
    if done:
        d.line((qx0 + 52, y + 16, qx0 + 52 + d.textlength(s, font=f(24)), y + 16), fill=MUTED, width=2)
text(qx0 + 20, qy + 186, "» Templo · 24 m al norponiente", 22, GOLD)

# ---------- etiqueta sobre Tenoch ----------
lx, ly = TENOCH_SCR[0] + 4, TENOCH_SCR[1] + 2
d.rounded_rectangle((lx - 86, ly - 22, lx + 86, ly + 22), 8, fill=OBS2, outline=GOLD, width=2)
text(lx, ly, "Tenoch", 28, GOLD, "mm")
d.polygon([(lx - 8, ly + 22), (lx + 8, ly + 22), (lx, ly + 32)], fill=GOLD)
bx, by = lx + 110, ly
d.rounded_rectangle((bx - 18, by - 18, bx + 18, by + 18), 6, fill=CREAM, outline=(0, 0, 0, 255), width=2)
text(bx, by, "E", 28, (30, 26, 28, 255), "mm", shadow=False)
text(bx + 28, by, "Hablar", 26, CREAM, "lm")

# ---------- barra de habilidades (abajo al centro) ----------
skills = [
    ("Z", "Ráfaga", (120, 200, 220, 255), 0.0),
    ("X", "Planeo", (64, 178, 140, 255), 0.0),
    ("C", "Remolino", (90, 150, 230, 255), 0.6),
    ("F", "Capturar", (196, 54, 40, 255), 0.0),
    ("R", "Atole", (220, 170, 80, 255), 0.0),
]
sw, gap = 96, 14
total = len(skills) * sw + (len(skills) - 1) * gap
x0 = W // 2 - total // 2
y0 = H - 24 - sw - 30
panel(x0 - 18, y0 - 14, x0 + total + 18, H - 20, 12)
for i, (key, name, col, cd) in enumerate(skills):
    x = x0 + i * (sw + gap)
    d.rounded_rectangle((x, y0, x + sw, y0 + sw), 10, fill=(34, 30, 32, 255), outline=GOLD, width=3)
    c = (x + sw // 2, y0 + sw // 2 - 4)
    if name in ("Ráfaga", "Remolino"):
        for r in (12, 22, 32):
            d.arc((c[0] - r, c[1] - r, c[0] + r, c[1] + r), 200 + r * 3, 520 - r * 2, fill=col, width=4)
    elif name == "Planeo":
        d.polygon([(c[0] - 34, c[1] + 10), (c[0], c[1] - 24), (c[0] + 34, c[1] + 10), (c[0], c[1])], fill=col, outline=(20, 60, 50, 255))
    elif name == "Capturar":
        d.ellipse((c[0] - 26, c[1] - 26, c[0] + 26, c[1] + 26), outline=col, width=6)
        d.line((c[0] + 14, c[1] + 18, c[0] + 34, c[1] + 34), fill=col, width=6)
    else:
        d.polygon([(c[0] - 22, c[1] - 14), (c[0] + 22, c[1] - 14), (c[0] + 16, c[1] + 24), (c[0] - 16, c[1] + 24)], fill=(170, 100, 60, 255), outline=(0, 0, 0, 255))
        d.ellipse((c[0] - 22, c[1] - 22, c[0] + 22, c[1] - 6), fill=col)
        text(x + sw - 10, y0 + sw - 30, "3", 24, CREAM, "ra")
    if cd > 0:
        d.rounded_rectangle((x + 3, y0 + 3 + int((sw - 6) * (1 - cd)), x + sw - 3, y0 + sw - 3), 8, fill=(10, 8, 10, 170))
        text(x + sw // 2, y0 + sw // 2, "2s", 30, CREAM, "mm")
    d.rounded_rectangle((x - 6, y0 - 8, x + 22, y0 + 20), 5, fill=CREAM, outline=(0, 0, 0, 255), width=2)
    text(x + 8, y0 + 6, key, 24, (30, 26, 28, 255), "mm", shadow=False)
    text(x + sw // 2, y0 + sw + 4, name, 22, CREAM, "ma")

# ---------- aviso (abajo a la izquierda) ----------
panel(24, H - 150, 520, H - 24, 10)
text(44, H - 136, "Códice", 26, GOLD)
text(44, H - 104, "Nueva entrada: Tenoch, guía de los mexicas.", 24, CREAM)
text(44, H - 74, "Arqueología · Tradición · Mito  [Tab]", 22, MUTED)

out = Image.alpha_composite(img, ov).convert("RGB")
out.save(OUT)
print("listo", OUT)
