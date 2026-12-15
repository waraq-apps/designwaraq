import io, struct, sys
from PIL import Image, ImageChops, ImageFilter

ROOT = sys.argv[1]
A = ROOT + "/assets/app-icon/"
FILL = 0.965  # the wider side of the artwork fills 96.5% of the box: a thin margin like Windows' own icons

src = Image.open(A + "designwaraq-1024.png").convert("RGBA")
box = src.split()[3].point(lambda v: 255 if v > 8 else 0).getbbox()
art = src.crop(box)
print("artwork", box, art.size)


def render(n):
    """The artwork scaled evenly (same proportions, no stretch) and centred in an n x n box."""
    scale = FILL * n / max(art.size)
    w, h = max(1, round(art.width * scale)), max(1, round(art.height * scale))
    # Premultiplied resize keeps edges clean; two steps keep small sizes crisp.
    # Colour is resized premultiplied (no dark fringes), then small sizes get a light sharpen.
    pm = Image.merge("RGBA", (*[ImageChops.multiply(c, art.split()[3]) for c in art.split()[:3]], art.split()[3]))
    im = pm.resize((w, h), Image.BOX if n <= 64 else Image.LANCZOS, reducing_gap=None)
    a = im.split()[3]
    rgb = [c.point(lambda v: v) for c in im.split()[:3]]
    rgb = [Image.eval(Image.composite(c, c, a), lambda v: v) for c in rgb]
    ch = []
    for c in im.split()[:3]:
        ch.append(Image.frombytes("L", c.size, bytes(min(255, round(v * 255 / max(1, av))) if av else 0 for v, av in zip(c.tobytes(), a.tobytes()))))
    im = Image.merge("RGBA", (*ch, a))
    if n <= 48:
        im = im.filter(ImageFilter.UnsharpMask(radius=0.6, percent=60, threshold=0))
    out = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    out.paste(im, ((n - w) // 2, (n - h) // 2), im)
    return out


sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
pngs = []
for n in sizes:
    b = io.BytesIO()
    render(n).save(b, "PNG", optimize=True)
    pngs.append(b.getvalue())
head = struct.pack("<HHH", 0, 1, len(sizes))
off = 6 + 16 * len(sizes)
ents, data = b"", b""
for n, p in zip(sizes, pngs):
    ents += struct.pack("<BBBBHHII", n % 256, n % 256, 0, 0, 1, 32, len(p), off + len(data))
    data += p
open(A + "designwaraq.ico", "wb").write(head + ents + data)
render(256).save(A + "designwaraq-windows-256.png", optimize=True)
for n in sizes:
    print(n, render(n).split()[3].point(lambda v: 255 if v > 8 else 0).getbbox())
