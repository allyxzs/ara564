#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460): a carteira de
associado carimbada, desenhada a partir da saída real da demo."""
import json
import os
import subprocess

from PIL import Image, ImageDraw, ImageFont

W, H = 820, 460
FUNDO, CARTAO, VERDE, VERDE_ESC, OURO, TINTA, VERMELHO, CREME = (
    (28, 47, 36), (247, 242, 223), (29, 92, 63), (22, 69, 47),
    (184, 134, 11), (36, 48, 31), (165, 42, 33), (242, 236, 216))


def fonte(tamanho, negrito=False, mono=False):
    if mono:
        candidatos = ("/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf"
                      if negrito else
                      "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",)
    else:
        candidatos = ("/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"
                      if negrito else
                      "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
                      "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf")
    for caminho in candidatos:
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def carimbo(texto, cor, angulo=-9):
    """Carimbo de tinta: retângulo duplo + texto, girado, com transparência."""
    largura = 34 + len(texto) * 17
    selo = Image.new("RGBA", (largura + 24, 64), (0, 0, 0, 0))
    d = ImageDraw.Draw(selo)
    d.rounded_rectangle([4, 10, largura + 18, 54], 7, outline=cor + (235,), width=5)
    d.rounded_rectangle([11, 17, largura + 11, 47], 5, outline=cor + (200,), width=2)
    d.text(((largura + 24) // 2, 32), texto, font=fonte(24, True, mono=True),
           fill=cor + (235,), anchor="mm")
    return selo.rotate(angulo, expand=True, resample=Image.BICUBIC)


def cena(demo, progresso=1.0, com_carimbo=True):
    """progresso anima as barras de benefícios; o carimbo desce no fim."""
    im = Image.new("RGB", (W, H), FUNDO)
    d = ImageDraw.Draw(im)
    d.text((W // 2, 30), "ARA 564 — Sindicatos & Associações",
           font=fonte(27, True), fill=CREME, anchor="mm")
    d.text((W // 2, 57), "associados, assembleias e benefícios coletivos",
           font=fonte(15), fill=(207, 216, 189), anchor="mm")
    # carteira plastificada
    d.rounded_rectangle([70, 76, W - 70, 392], 22, fill=CARTAO,
                        outline=OURO, width=3)
    d.rounded_rectangle([82, 88, W - 82, 380], 16, outline=VERDE, width=2)
    # faixa verde + selo dourado
    d.rounded_rectangle([70, 76, W - 70, 140], 22, fill=VERDE)
    d.rectangle([70, 118, W - 70, 140], fill=VERDE)
    d.text((104, 102), "SINDICATO DOS TRABALHADORES DO VALE",
           font=fonte(16, True), fill=CARTAO, anchor="lm")
    d.text((104, 126), "C A R T E I R A   D E   A S S O C I A D O",
           font=fonte(12, True), fill=(232, 217, 143), anchor="lm")
    d.ellipse([W - 150, 84, W - 92, 142], fill=(196, 154, 44),
              outline=(122, 92, 8), width=3)
    d.text((W - 121, 104), "ARA", font=fonte(11, True), fill=(92, 69, 4),
           anchor="mm")
    d.text((W - 121, 124), "564", font=fonte(19, True), fill=(92, 69, 4),
           anchor="mm")
    a = demo["associados"][0]
    # foto 3x4
    d.rounded_rectangle([104, 162, 196, 276], 6, fill=(223, 228, 210),
                        outline=(138, 154, 114), width=2)
    d.ellipse([128, 182, 172, 226], fill=(125, 143, 102))
    d.pieslice([112, 222, 188, 292], 180, 360, fill=(93, 112, 80))
    d.text((150, 264), "3 × 4", font=fonte(11), fill=(68, 84, 58), anchor="mm")
    # campos datilografados
    campos = [("NOME DO ASSOCIADO", a["nome"].upper()),
              ("CATEGORIA", f"{a['categoria']} · desde {a['admissao']}"),
              ("ÚLTIMA CONTRIBUIÇÃO", a["ultima_contribuicao"])]
    y = 168
    for rotulo, valor in campos:
        d.text((222, y), rotulo, font=fonte(10, True), fill=(109, 122, 85),
               anchor="lm")
        d.text((222, y + 19), valor, font=fonte(17, True, mono=True),
               fill=TINTA, anchor="lm")
        d.line([222, y + 34, W - 108, y + 34], fill=(154, 165, 131), width=1)
        y += 46
    # barras de benefícios usados (dados reais da demo)
    y = 312
    for b in demo["beneficios"][:2]:
        d.text((104, y), b["rotulo"], font=fonte(13), fill=TINTA, anchor="lm")
        d.rounded_rectangle([292, y - 8, 560, y + 8], 7,
                            fill=(231, 224, 194), outline=(184, 176, 131))
        largura = 268 * b["pct_dos_ativos"] / 100 * progresso
        if largura > 4:
            d.rounded_rectangle([292, y - 8, 292 + largura, y + 8], 7,
                                fill=VERDE)
        d.text((570, y), f"{b['associados']} ({str(b['pct_dos_ativos']).replace('.', ',')}%)",
               font=fonte(13, True), fill=TINTA, anchor="lm")
        y += 28
    # código de barras
    x = 104
    for largura_barra in (3, 1, 5, 2, 2, 6, 1, 3, 4, 1, 2, 5, 3, 1, 6, 2):
        d.rectangle([x, 356, x + largura_barra, 380], fill=TINTA)
        x += largura_barra + 4
    d.text((x + 10, 368), f"MATRÍCULA {a['matricula']}",
           font=fonte(12, True, mono=True), fill=TINTA, anchor="lm")
    if com_carimbo:
        selo = carimbo("EM DIA", (29, 107, 69))
        im.paste(selo, (W - 345, 220), selo)
        d = ImageDraw.Draw(im)
    d.text((W // 2, 416),
           f"{demo['ativos']} ativos · {demo['em_dia']} em dia "
           f"({str(demo['adimplencia_pct']).replace('.', ',')}%) · "
           f"{demo['elegiveis']} elegíveis · {demo['usos_totais']} usos de benefícios",
           font=fonte(16, True), fill=CREME, anchor="mm")
    d.text((W // 2, 440), "carteira, atas e quórum sem sair desta máquina",
           font=fonte(13), fill=(185, 196, 164), anchor="mm")
    return im


def main():
    raiz = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
    saida = subprocess.run([os.path.join(raiz, "bin/ara564"), "demo"],
                           capture_output=True, text=True, check=True)
    demo = json.loads(saida.stdout)
    cena(demo, 1.0, com_carimbo=True).save(
        os.path.join(raiz, "assets/print.png"))
    quadros = ([cena(demo, p / 6, com_carimbo=False) for p in range(0, 7)]
               + [cena(demo, 1.0, com_carimbo=False)]
               + [cena(demo, 1.0, com_carimbo=True)] * 4)
    quadros[0].save(os.path.join(raiz, "assets/demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=400, loop=0)
    print(f"print.png e demo.gif gerados ({len(quadros)} quadros)")


if __name__ == "__main__":
    main()
