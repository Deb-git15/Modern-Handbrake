# Makes lenses.json for the app from the Lensfun database (https://github.com/lensfun/lensfun, folder data/db, CC BY-SA 3.0).
# python tools/lenses.py path/to/lensfun/data/db lenses.json
import glob, json, sys
import xml.etree.ElementTree as ET

def names(e, tag):
    out = []
    for n in e.findall(tag):
        if n.get('lang', 'en') != 'en': # the first one has no language, some are German
            continue
        t = ' '.join((n.text or '').split())
        if t and t not in out:
            out.append(t)
    return out

def nums(e, keys):
    return [float(e.get(k, 0)) for k in keys]

cameras, lenses = [], []
for path in sorted(glob.glob(sys.argv[1] + '/*.xml')):
    root = ET.parse(path).getroot()
    for c in root.findall('camera'):
        cameras.append([names(c, 'maker')[0], names(c, 'model'), c.findtext('mount', '').strip(), float(c.findtext('cropfactor', '1'))])
    for l in root.findall('lens'):
        cal = l.find('calibration')
        if cal is None:
            continue
        bend, edge, dark = [], [], {}
        for d in cal.findall('distortion'):
            kind = {'ptlens': 'abc', 'poly3': ['k1'], 'poly5': ['k1', 'k2']}.get(d.get('model'))
            if kind:
                bend.append([float(d.get('focal')), *nums(d, kind)])
        for t in cal.findall('tca'):
            if t.get('model') == 'linear':
                edge.append([float(t.get('focal')), 0, 0, float(t.get('kr', 1)), 0, 0, float(t.get('kb', 1))])
            elif t.get('model') == 'poly3':
                edge.append([float(t.get('focal')), *nums(t, ['br', 'cr']), float(t.get('vr', 1)), *nums(t, ['bb', 'cb']), float(t.get('vb', 1))])
        for v in cal.findall('vignetting'):
            if v.get('model') == 'pa': # only the farthest distance, cameras rarely store it
                key = (float(v.get('focal')), float(v.get('aperture')))
                far = float(v.get('distance', 0))
                if key not in dark or dark[key][0] < far:
                    dark[key] = (far, [*key, *nums(v, ['k1', 'k2', 'k3'])])
        if not (bend or edge or dark):
            continue
        ratio = l.findtext('aspect-ratio', '3:2')
        a, _, b = ratio.partition(':')
        lenses.append({'n': names(l, 'model'), 'v': (names(l, 'maker') or [''])[0], 'm': names(l, 'mount'), 'c': float(l.findtext('cropfactor', '1')),
                       'r': round(float(a) / float(b or 1), 3), 'bend': sorted(bend), 'edge': sorted(edge), 'dark': sorted(v[1] for v in dark.values())})
json.dump({'cameras': cameras, 'lenses': lenses}, open(sys.argv[2], 'w', encoding='utf8'), ensure_ascii=False, separators=(',', ':'))
print(len(cameras), 'cameras,', len(lenses), 'lenses')
