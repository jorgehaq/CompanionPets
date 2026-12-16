---
node: hp
cwd: /opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny
kind: shell
timeout: 600
origen: chat
cadena: 3
---

# 049: parpadeo-2-frames-frame-2-base-con-los-ojos-tapados-banda-de

```bash
cd /opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny

if [ ! -x /tmp/pyenv/bin/python ]; then
  python3 -m venv /tmp/pyenv && /tmp/pyenv/bin/pip install --quiet pillow
fi

/tmp/pyenv/bin/python - <<'PYEOF'
from PIL import Image
from pathlib import Path
import sys

orig = Path('/tmp/sprite-orig')
dest_dir = Path('packs/bugs-bunny/sprites')
W, H = 260, 480

def transparencia(im):
    h = im.getchannel('A').histogram()
    return (h[0] + sum(h[1:40])) / max(1, sum(h))

def encajar(im, w, h):
    bbox = im.getchannel('A').getbbox()
    if not bbox:
        return None
    im = im.crop(bbox)
    r = min((w * 0.96) / im.width, (h * 0.97) / im.height)
    nw, nh = max(1, round(im.width * r)), max(1, round(im.height * r))
    im = im.resize((nw, nh), Image.LANCZOS)
    lienzo = Image.new('RGBA', (w, h), (0, 0, 0, 0))
    lienzo.paste(im, ((w - nw) // 2, (h - nh) // 2), im)
    return lienzo

def elegir(paths, trans_min=0.08, aspecto=None):
    cands = []
    for p in paths:
        try:
            im = Image.open(p).convert('RGBA')
        except Exception as e:
            print('  ilegible', p.name, e)
            continue
        a = im.getchannel('A').getbbox()
        if not a:
            print('  todo transparente', p.name)
            continue
        w, h = a[2] if False else a[2] - a[0], a[3] - a[1]
        tf = transparencia(im)
        print('  %s: %dx%d trans=%.0f%% bbox=%dx%d ratio=%.2f' % (p.name, im.width, im.height, tf * 100, w, h, h / max(1, w)))
        if tf >= trans_min and w > 30 and h > 30:
            if aspecto and not (aspecto[0] <= h / max(1, w) <= aspecto[1]):
                continue
            cands.append((p, im, w * h))
    if not cands:
        return None
    cands.sort(key=lambda c: c[2])
    return cands[-1]

bunny = elegir([p for p in orig.glob('*.png') if 'bug' in p.name.lower() or 'bunny' in p.name.lower()], aspecto=(0.6, 6.0))
zan_fuente = elegir([p for p in orig.glob('*.png') if 'carrot' in p.name.lower()], porque=1) if False else elegir([p for p in orig.glob('*.png') if 'carrot' in p.name.lower()], aspecto=(1.2, 6.0))
print('ELEGIDO conejo:', bunny[0].name if bunny else None)
print('ELEGIDO zanahoria:', zan_fuente[0].name if zan_fuente else None)
if not bunny or not zan_fuente:
    print('No hay imagen valida; no se escribio nada')
    sys.exit(1)

base = encajar(bunny[1], W, H)

# parpadeo: 2 frames; frame 2 = base con los ojos tapados (banda de piel en la franja alta)
f2 = base.copy()
px = f2.load()
col = []
ya = False
# color de piel: mediana de los pixeles opacos justo encima de la banda (0..0.22H)
cols = [[], [], []]
for y in range(0, int(H * 0.22)):
    for x in range(W):
        r_, g_, b_, a_ = px[x, y]
        if a_ > 200:
            cols[0].append(r_); cols[1].append(g_); cols[2].append(b_)
if cols[0]:
    sk = tuple(sorted(cols[c])[len(cols[c]) // 2] for c in range(3))
else:
    sk = (120, 96, 78)
y0, y1 = int(H * 0.26), int(H * 0.33)
for y in range(y0, y1):
    for x in range(W):
        r_, g_, b_, a_ = px[x, y]
        if a_ > 200:
            px[x, y] = (sk[0], sk[1], sk[2], a_)

parp = Image.new('RGBA', (W * 2, H), (0, 0, 0, 0))
parp.paste(base, (0, 0), base)
parp.paste(f2, (W, 0), f2)

# zanahoria: 8 frames, encogida de a poco (simula mordiscos)
zan = Image.new('RGBA', (W * 8, H), (0, 0, 0, 0))
zan_base = encajar(zan_fuente[1], W, H)   # alto aprovechado H*0.97 centrado
bbox = zan_base.getchannel('A').getbbox()
if bbox:
    zc = zan_base.crop(bbox)
top = bbox[1]
for i in range(8):
    alto = max(40, round(zc.height * (1 - 0.09 * i)))
    trozo = zc.crop((0, i * 0, zc.width, alto))
    x0 = (W - trozo.width) // 2
    zan.paste(trozo, (i * W + x0, top + (bbox[3] - bbox[1] - alto)), trozo)

dest_dir.mkdir(exist_ok=True)
base.save(dest_dir / 'base.png')
parp.save(dest_dir / 'parpadeo.png')
zan.save(dest_dir / 'zanahoria.png')

for p in (dest_dir / 'base.png', dest_dir / 'parpadeo.png', dest_dir / 'zanahoria.png'):
    im = Image.open(p)
    a = im.getchannel('A')
    print('escrito', p, im.size, 'opacos=%d' % sum(a.histogram()[41:]))
PYEOF

PATH="$HOME/.cargo/bin:$PATH" npm run test -- packs; echo "test packs rc=$?"
ls -l packs/bugs-bunny/sprites/
```
