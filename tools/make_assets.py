#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Reflects the real UI: flag-green dark glass dashboard with a clickable
poster wall (tilted posters, pins, completeness bars, risk pills).
Demo data is fictional.
"""
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
GREEN = (34, 197, 94)
GREEN_D = (22, 163, 74)
YELLOW = (250, 204, 21)
BLUE = (37, 99, 235)


def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf" % ("-Bold" if bold else "")
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()


POSTERS = [
    ("Encontro Imaginado", "de Violeiros", "Praca Central Ficticia", 55.6, 63, (249, 115, 22)),
    ("festa inventada da", "colheita verde", "vila exemplo", 88.9, 50, YELLOW),
    ("Celebracao Ficticia", "do Rio", "Margem Modelo", 77.8, 33, GREEN),
    ("Mostra Ficticia", "de Rua", "Bairro Modelo", 100.0, 25, GREEN),
    ("Feira Inventada de", "Artesanato", "Vila Exemplo", 88.9, 13, GREEN),
    ("Festa Inventada da", "Colheita Verde", "Vila Exemplo", 100.0, 0, GREEN),
]


def poster(d, x, y, w, h, data, t, highlighted):
    name1, name2, place, comp, risk, col = data
    outline = YELLOW + (255,) if highlighted else (134, 239, 172, 130)
    d.rounded_rectangle([x, y, x + w, y + h], 14, fill=(20, 83, 45, 120),
                        outline=outline, width=3 if highlighted else 2)
    # pin
    cx = x + w // 2
    d.ellipse([cx - 9, y - 9, cx + 9, y + 9], fill=YELLOW, outline=(0, 0, 0, 90))
    # flag stripe
    d.rounded_rectangle([x + 16, y + 18, x + w - 16, y + 28], 5, fill=GREEN)
    d.rectangle([x + 16 + (w - 32) * 0.62, y + 18, x + 16 + (w - 32) * 0.84, y + 28], fill=YELLOW)
    d.rectangle([x + 16 + (w - 32) * 0.84, y + 18, x + w - 16, y + 28], fill=BLUE)
    d.text((x + 16, y + 42), name1, font=font(19, True), fill=(236, 253, 245))
    d.text((x + 16, y + 66), name2, font=font(19, True), fill=(236, 253, 245))
    d.text((x + 16, y + 96), place, font=font(15), fill=(167, 215, 184))
    d.text((x + 16, y + 126), "completeness %.1f%%" % comp, font=font(14), fill=(220, 252, 231))
    bw = w - 32
    d.rounded_rectangle([x + 16, y + 148, x + 16 + bw, y + 162], 7, fill=(255, 255, 255, 35))
    d.rounded_rectangle([x + 16, y + 148, x + 16 + bw * comp / 100.0 * (0.75 + 0.25 * t),
                         y + 162], 7, fill=GREEN)
    d.rounded_rectangle([x + 16, y + 176, x + 16 + 150, y + 206], 15, fill=col + (70,),
                        outline=col + (220,), width=2)
    d.text((x + 28, y + 182), "risk %d" % risk, font=font(16, True), fill=(255, 255, 255))


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (4, 21, 12))
    d = ImageDraw.Draw(img, "RGBA")
    for yy in range(H):
        d.line([(0, yy), (W, yy)], fill=(4 + int(8 * yy / H), 21 + int(22 * yy / H),
                                         12 + int(14 * yy / H)))
    d.ellipse([-200, -240, 420, 320], fill=GREEN_D + (60,))
    d.ellipse([860, -160, 1340, 260], fill=YELLOW + (28,))
    # top pills
    d.rounded_rectangle([48, 34, 620, 90], 28, fill=(255, 255, 255, 16),
                        outline=(134, 239, 172, 70))
    d.text((72, 48), "ARA 1367 · Popular Festivals Archive", font=font(24, True),
           fill=(236, 253, 245))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 34, x + 60, 90], 28,
                            fill=GREEN if i == 0 else (255, 255, 255, 20))
        d.text((x + 15, 50), lab, font=font(20, True),
               fill=(4, 21, 12) if i == 0 else (220, 252, 231))
    d.text((52, 112), "Poster wall · fictional demo records", font=font(29, True),
           fill=(240, 253, 244))
    # stat pills row
    stats = [("6", "records"), ("85.2%", "completeness"), ("30.7", "mean risk"),
             ("1", "duplicate group")]
    for i, (val, lab) in enumerate(stats):
        x = 48 + i * 282
        d.rounded_rectangle([x, 162, x + 262, 238], 22, fill=(255, 255, 255, 14),
                            outline=(134, 239, 172, 60))
        d.text((x + 20, 176), val, font=font(34, True), fill=(74, 222, 128))
        d.text((x + 20, 214), lab, font=font(15), fill=(167, 215, 184))
    # poster wall 3x2, highlight cycles with t
    hi = int(t * 6) % 6
    for i, data in enumerate(POSTERS):
        x = 48 + (i % 3) * 378
        y = 278 + (i // 3) * 238 + (8 if i % 3 == 1 else 0)
        poster(d, x, y, 346, 218, data, t, i == hi)
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=150, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
