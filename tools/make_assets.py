#!/usr/bin/env python3
"""Desenha assets/print.png e assets/demo.gif do ARA 897 com PIL:
galeria branca minimalista, cadeira no centro, relógio de parede e
fichas dos atos pregadas na parede. Sem rede, determinístico."""
import math
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
ASSETS = os.path.join(RAIZ, "assets")
os.makedirs(ASSETS, exist_ok=True)

PRETO = (17, 17, 17)
VERMELHO = (200, 16, 46)
CINZA = (102, 102, 102)


def fonte(tamanho, negrito=False):
    nomes = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf" if negrito
        else "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if negrito
        else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ]
    for nome in nomes:
        if os.path.exists(nome):
            return ImageFont.truetype(nome, tamanho)
    return ImageFont.load_default()


ATOS = [
    ("19:00–19:10", "A cadeira espera", "10 min · foto"),
    ("19:15–19:30", "Sentar sem pressa", "15 min · vídeo"),
    ("19:35–19:55", "O minuto emprestado", "20 min · áudio"),
    ("20:00–20:10", "Retrato de costas", "10 min · foto"),
    ("20:15–20:20", "Relato final", "5 min · relato"),
]


def desenhar_relogio(d, cx, cy, r, hora, minuto):
    d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(255, 255, 255),
              outline=PRETO, width=6)
    for ang in range(0, 360, 30):
        rad = math.radians(ang - 90)
        d.line([cx + (r - 14) * math.cos(rad), cy + (r - 14) * math.sin(rad),
                cx + (r - 5) * math.cos(rad), cy + (r - 5) * math.sin(rad)],
               fill=PRETO, width=3)
    ah = math.radians(((hora % 12) + minuto / 60) * 30 - 90)
    am = math.radians(minuto * 6 - 90)
    d.line([cx, cy, cx + r * 0.52 * math.cos(ah), cy + r * 0.52 * math.sin(ah)],
           fill=PRETO, width=8)
    d.line([cx, cy, cx + r * 0.78 * math.cos(am), cy + r * 0.78 * math.sin(am)],
           fill=VERMELHO, width=5)
    d.ellipse([cx - 6, cy - 6, cx + 6, cy + 6], fill=PRETO)


def desenhar_cadeira(d, cx, base, escala=1.0):
    w = 78 * escala
    topo = base - 215 * escala
    assento = base - 92 * escala
    for x in (cx - w / 2, cx + w / 2):
        d.line([x, topo, x, assento], fill=PRETO, width=8)
    for frac in (0.22, 0.48):
        y = topo + (assento - topo) * frac
        d.line([cx - w / 2, y, cx + w / 2, y], fill=PRETO, width=7)
    d.line([cx - w / 2 - 14 * escala, assento, cx + w / 2 + 14 * escala, assento],
           fill=PRETO, width=9)
    d.line([cx - w / 2 + 4, assento, cx - w / 2 - 6 * escala, base], fill=PRETO, width=8)
    d.line([cx + w / 2 - 4, assento, cx + w / 2 + 6 * escala, base], fill=PRETO, width=8)
    y = assento + (base - assento) * 0.55
    d.line([cx - w / 2 - 2, y, cx + w / 2 + 2, y], fill=PRETO, width=5)


def cena(destacado=-1, hora=20, minuto=20):
    img = Image.new("RGB", (1200, 760), (253, 253, 252))
    d = ImageDraw.Draw(img)
    d.rectangle([0, 0, 1199, 759], outline=(205, 205, 198), width=3)
    d.text((48, 34), "Cadeira vazia, relógio cheio · ARA 897",
           font=fonte(34), fill=PRETO)
    d.text((48, 82), "Performance Art — galeria branca · 127.0.0.1:8970",
           font=fonte(19), fill=CINZA)
    desenhar_relogio(d, 1062, 168, 82, hora, minuto)
    # fichas dos atos na parede
    for i, (horario, titulo, detalhe) in enumerate(ATOS):
        x = 48 + (i % 3) * 252
        y = 140 + (i // 3) * 168
        borda = VERMELHO if i == destacado else (217, 217, 211)
        largura = 4 if i == destacado else 2
        d.rectangle([x, y, x + 228, y + 142], fill=(255, 255, 255),
                    outline=borda, width=largura)
        d.ellipse([x + 108, y - 7, x + 122, y + 7], fill=VERMELHO)
        d.text((x + 16, y + 16), horario, font=fonte(17), fill=VERMELHO)
        palavras, linhas, atual = titulo.split(), [], ""
        for p in palavras:
            if len(atual + " " + p) > 17 and atual:
                linhas.append(atual); atual = p
            else:
                atual = (atual + " " + p).strip()
        linhas.append(atual)
        for j, linha in enumerate(linhas[:2]):
            d.text((x + 16, y + 46 + j * 27), linha, font=fonte(21), fill=PRETO)
        d.text((x + 16, y + 104), detalhe, font=fonte(16), fill=CINZA)
    # chão e cadeira
    d.rectangle([0, 668, 1200, 760], fill=(233, 233, 229))
    d.line([0, 668, 1200, 668], fill=(216, 216, 210), width=3)
    d.ellipse([880, 700, 1120, 728], fill=(218, 218, 212))
    desenhar_cadeira(d, 1000, 716)
    d.text((48, 700), "5 atos · 80 min · 19:00–20:20 · sem erros nem alertas",
           font=fonte(21), fill=PRETO)
    return img


def main():
    cena().save(os.path.join(ASSETS, "print.png"))
    quadros = []
    for i in range(5):
        fim = ATOS[i][0].split("–")[1]
        h, m = (int(x) for x in fim.split(":"))
        quadros.append(cena(destacado=i, hora=h, minuto=m))
    quadros.append(cena(destacado=-1, hora=20, minuto=20))
    quadros[0].save(os.path.join(ASSETS, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=650, loop=0)
    print("assets/print.png e assets/demo.gif desenhados")


if __name__ == "__main__":
    main()
