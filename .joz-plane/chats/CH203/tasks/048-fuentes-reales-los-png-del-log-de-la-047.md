---
node: hp
cwd: /opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny
kind: shell
timeout: 600
origen: chat
cadena: 2
---

# 048: fuentes-reales-los-png-del-log-de-la-047

```bash
cd /opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny

ls -la /tmp/sprite-orig/ | head -40
ls -l /tmp/pyenv/bin/python 2>&1 | head -1
find packs/bugs-bunny -type f -exec ls -l {} +
cat packs/bugs-bunny/manifest.json

if [ ! -x /tmp/pyenv/bin/python ]; then
  python3 -m venv /tmp/pyenv && /tmp/pyenv/bin/pip install --quiet pillow
fi

/tmp/pyenv/bin/python - <<'EOF'
from PIL import Image
from pathlib import Path
import sys

root = Path('packs/bugs-bunny')
pngs = sorted(root.rglob('*.png'))
orig = Path('/tmp/sprite-orig')

def encajar(img, w, h):
    """Recorta el alfa, agranda sin deformar y centra en lienzo w x h."""
    bbox = img.split()[-1].getbbox()
    img = img.crop(bbox)
    r = min((w * 0.94) / img.width, (h * 0.96) / img.height)
    nw, nh = max(1, round(img.width * r)), max(1, round(img.height * r))
    img = img.resize((nw, nh), Image.LANCZOS)
    lienzo = Image.new('RGBA', (w, h), (0, 0, 0, 0))
    lienzo.paste(img, ((w - nw) // 2, (h - nh) // 2), img)
    return lienzo

# fuentes reales (los PNG del log de la 047)
bunny_src = sorted(p for p in orig.glob('*.png') if ('bug' in p.name.lower() or 'bunny' in p.name.lower()))
carrot_src = sorted(p for p in orig.glob('*.png') if 'carrot' in p.name.lower())
print('candidatos conejo:', [p.name for p in bunny_src])
print('candidatos zanahoria:', [p.name for p in carrot_src])

if bunny_src:
    bunny = max((Image.open(p).convert('RGBA') for p in bunny_src), key=lambda i: i.width * i.height)
    base = encajar(bunny, 260, 480)

    # parpadeo: 2 frames (base + párpado cerrado pintado con el color de piel de la franja alta)
    f1 = base.copy()
    px = f1.load()
    opacos = [(x, y) for y in range(0, 160) for x in range(260) if px[x, y][3] > 200]
    if opacos:
        col = (120, 96, 78)
        # banda de ojos = algo por debajo de la coronilla
        y0, y1 = 120, 150
        for y in range(y0, y1):
            for x in range(260):
                if px[x, y][3] > 200:
                    px[x, y] = (col[0], col[1], col[2], px[x, y][3])
    parp = Image.new('RGBA', (520, 480), (0, 0, 0, 0))
    parp.paste(base, (0, 0), base)
    parp.paste(f1, (260, 0), f1)

    # zanahoria: 8 frames, cada uno más comida que el anterior
    carrot = max((Image.open(p).convert('RGBA') for p in carrot_src), key=lambda i: i.width * i.height)
    zan = Image.new('RGBA', (2080, 480), (0, 0, 0,mor)])
    for i in range(8):
        kb = encajar(carrot, 260, 480)
        # recorta la parte inferior para simular mordiscos
        alto = 460 - i * 50
        kb = kb.crop((0, 0, 260, max(80, alto))).resize((260, 480)) if alto < 480 else kb
        zan.paste(kb, (i * 260, 0), kb)

    # escribe conservando los nombres existentes, emparejando por ancho
    for p in pngs:
        im = Image.open(p)
        w = im.width
        if w == 260:
            dest = base
        elif w == 520:
            dest = parp
        elif w >= 2000:
            dest = zan
        else:
            print('sin regla para', p, im.size)
            continue
        dest.save(p)
        print('escrito', p, dest.size)
else:
    print('NO HAY IMAGEN DE CONEJO EN /tmp/sprite-orig; no se tocó nada')
    sys.exit(0)
EOF

PATH="$HOME/.cargo/bin:$PATH" npm run test -- packs
"test packs rc=$?"
ls -l packs/bugs-bunny/
```
