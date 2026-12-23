"""Build a portable UI review canvas from JSON and verified local captures (Python 3.10+)."""
import argparse
from functools import partial
import hashlib
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import json
import math
from pathlib import Path
import re
import shutil
import signal
import struct
import tempfile
import xml.etree.ElementTree as ET
from xml.dom import minidom
import zlib

RUNTIME = Path(__file__).resolve().parent
# Official GitHub Mona Sans variable font (opsz + wght, native double-story "a", SIL OFL-1.1),
# self-hosted inside the static export so reviews make zero remote network requests.
FONT_FILE = 'mona-sans.woff2'


def require(condition, message):
    if not condition:
        raise ValueError(message)


def number(value):
    return type(value) in (int, float) and math.isfinite(value)


def point(value):
    return isinstance(value, list) and len(value) == 2 and all(number(n) for n in value)


def text(value):
    return isinstance(value, str) and value.strip() != ''


def validate(data, base):
    """The single build-time contract; runtime guards only protect opening broken exports."""
    if not isinstance(data, dict):
        raise ValueError('Journey JSON must be an object')
    looks_like_spec = ('nodes' in data or 'defaultProvenance' in data) and ('graph' not in data or data.get('schemaVersion') != 2)
    if looks_like_spec:
        raise ValueError('Input looks like a concise layout spec; run layout.py first to produce a v2 journey.json')
    require(data.get('schemaVersion') == 2, 'schemaVersion must be 2')
    for key in ('id', 'title'):
        require(isinstance(data.get(key), str) and data[key].strip(), f'{key} is required')
    require(isinstance(data.get('subtitle', ''), str), 'subtitle must be text')
    if 'install' in data:
        require(text(data['install']), 'install must be nonempty text')
    if 'repo' in data:
        require(isinstance(data['repo'], str) and re.fullmatch(r'https://[^\s]+', data['repo']) is not None, 'repo must be an https:// URL')
    platforms = ('desktop-web', 'mobile')
    require(data.get('platform', 'desktop-web') in platforms, 'platform must be desktop-web or mobile')
    graph = data.get('graph')
    require(isinstance(graph, dict), 'graph is required')
    require(all(number(graph.get(k)) and graph[k] > 0 for k in ('width', 'height')), 'Invalid canvas size')
    require(isinstance(graph['nodes'], list) and graph['nodes'], 'A journey needs nodes')
    branches = data.get('branches', [])
    nodes = graph['nodes'] + [n for b in branches for n in b['nodes']]
    ids = [n['id'] for n in nodes]
    require(all(isinstance(i, str) and re.fullmatch(r'[A-Za-z][A-Za-z0-9_-]*', i) for i in ids), 'Use CSS-safe node IDs')
    require(len(ids) == len(set(ids)), 'Duplicate node ID')
    main_ids = {n['id'] for n in graph['nodes']}
    screen_ids = {n['id'] for n in graph['nodes'] if n['kind'] == 'screen'}
    branch_ids = [b['id'] for b in branches]
    require(all(isinstance(i, str) and i for i in branch_ids) and len(branch_ids) == len(set(branch_ids)), 'Invalid branch IDs')
    for n in nodes:
        require(n['kind'] in ('screen', 'decision', 'text'), f"{n['id']}: invalid kind")
        require(isinstance(n['title'], str) and n['title'].strip(), f"{n['id']}: missing title")
        require(all(number(n[k]) and n[k] >= 0 for k in ('x', 'y')), f"{n['id']}: invalid position")
        require(number(n.get('width', 160)) and n.get('width', 160) > 0, f"{n['id']}: invalid width")
        require(n['kind'] != 'screen' or n.get('screen') in data['screens'], f"{n['id']}: unknown screenshot")
    groups = [(graph['edges'], main_ids)]
    for b in branches:
        require(b['from'] in screen_ids and b['nodes'], f"{b['id']}: branch must start on a main screen")
        require(all(isinstance(b.get(k), str) and b[k].strip() for k in ('title', 'action')), 'Missing branch labels')
        bounds = b['bounds']
        require(all(number(bounds[k]) and bounds[k] >= 0 for k in ('x', 'y', 'width', 'height')) and bounds['width'] > 0 and bounds['height'] > 0, 'Invalid branch bounds')
        if 'hotspot' in b:
            h = b['hotspot']
            require(len(h) == 4 and all(number(v) and 0 <= v <= 100 for v in h) and h[2] > 0 and h[3] > 0 and h[0] + h[2] <= 100 and h[1] + h[3] <= 100, 'Invalid hotspot percentages')
        groups.append((b['edges'], main_ids | {n['id'] for n in b['nodes']}))
    for edges, visible_ids in groups:
        for e in edges:
            require(e['from'] in visible_ids and e['to'] in visible_ids, 'Edge references a missing or collapsed node')
            require(len(e['points']) >= 2 and all(point(p) for p in e['points']), 'Invalid edge points')
            require(e.get('tone', 'neutral') in ('neutral', 'error'), 'Only failures use semantic edge colors')
            require(not e.get('label') or (isinstance(e['label'], str) and point(e.get('labelAt'))), 'A labeled edge needs labelAt')
    require(all(target in ids for target in data.get('nodeAliases', {}).values()), 'Unknown alias target')
    files = {}
    for key, screen in data['screens'].items():
        require(set(screen.get('variants', {})) == {'light', 'dark'}, f'{key}: light and dark captures are required')
        require(screen.get('platform', 'desktop-web') in platforms, f'{key}: platform must be desktop-web or mobile')
        for theme, v in screen['variants'].items():
            src = Path(v['src'])
            require(not src.is_absolute() and src.parts and src.parts[0] == 'assets' and '..' not in src.parts, f'{key}: capture path must be inside assets/')
            image = (base / src).resolve()
            require(image.is_relative_to(base.resolve()) and image.is_file(), f'{key}: missing or external capture')
            require(image.suffix.lower() in ('.png', '.jpg', '.jpeg', '.webp'), f'{key}: use raster screenshots')
            require(all(number(v.get(k)) and v[k] > 0 for k in ('width', 'height')), f'{key}: invalid image dimensions')
            require(hashlib.sha256(image.read_bytes()).hexdigest() == v.get('sha256'), f'{key}/{theme}: screenshot checksum mismatch')
            provenance = v.get('provenance', {})
            require(all(provenance.get(k) for k in ('sourceRevision', 'device', 'runtime', 'locale', 'captureDate')), f'{key}/{theme}: missing capture provenance')
            require(type(provenance.get('fixture')) is bool and provenance.get('theme') == theme, f'{key}/{theme}: declare fixture and theme')
            files[src] = image
    return files


def minify_css(source):
    """Strip comments and excess whitespace without breaking calc() or string tokens."""
    out = re.sub(r'/\*.*?\*/', '', source, flags=re.S)
    lines = [line.strip() for line in out.splitlines() if line.strip()]
    return '\n'.join(lines) + '\n'


def minify_js(source):
    """Strip comments and blank lines safely while preserving strings, templates, and regexes."""
    out = []
    i, n = 0, len(source)
    prev_sig = ''
    regex_prev = set('(,=:[!&|?{};+-*/%^~<>')
    while i < n:
        ch = source[i]
        nxt = source[i + 1] if i + 1 < n else ''
        # String or template literal.
        if ch in ('"', "'", '`'):
            quote = ch
            out.append(ch)
            i += 1
            while i < n:
                c = source[i]
                out.append(c)
                if c == '\\' and i + 1 < n:
                    i += 1
                    out.append(source[i])
                elif c == quote:
                    i += 1
                    break
                i += 1
            prev_sig = quote
            continue
        # Line comment.
        if ch == '/' and nxt == '/':
            i += 2
            while i < n and source[i] != '\n':
                i += 1
            continue
        # Block comment.
        if ch == '/' and nxt == '*':
            i += 2
            while i + 1 < n and not (source[i] == '*' and source[i + 1] == '/'):
                i += 1
            i += 2
            continue
        # Regex literal heuristic (after operator/delimiter or return/case).
        if ch == '/' and (not prev_sig or prev_sig in regex_prev):
            out.append(ch)
            i += 1
            in_class = False
            while i < n:
                c = source[i]
                out.append(c)
                if c == '\\' and i + 1 < n:
                    i += 1
                    out.append(source[i])
                elif c == '[':
                    in_class = True
                elif c == ']':
                    in_class = False
                elif c == '/' and not in_class:
                    i += 1
                    break
                elif c == '\n':
                    i += 1
                    break
                i += 1
            prev_sig = '/'
            continue
        out.append(ch)
        if not ch.isspace():
            prev_sig = ch
        i += 1
    lines = [line.strip() for line in ''.join(out).splitlines() if line.strip()]
    return '\n'.join(lines) + '\n'


def _srgb_to_linear(c):
    v = c / 255.0
    return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4


def _rgb_to_oklab(r, g, b):
    rl, gl, bl = _srgb_to_linear(r), _srgb_to_linear(g), _srgb_to_linear(b)
    l = 0.4122214708 * rl + 0.5363325363 * gl + 0.0514459929 * bl
    m = 0.2119034982 * rl + 0.6806995451 * gl + 0.1073969566 * bl
    s = 0.0883024619 * rl + 0.2817188376 * gl + 0.6299787005 * bl
    l_ = math.copysign(abs(l) ** (1.0 / 3.0), l)
    m_ = math.copysign(abs(m) ** (1.0 / 3.0), m)
    s_ = math.copysign(abs(s) ** (1.0 / 3.0), s)
    return (
        0.2104542553 * l_ + 0.7936177850 * m_ - 0.0040720468 * s_,
        1.9779984951 * l_ - 2.4285922050 * m_ + 0.4505937099 * s_,
        0.0259040371 * l_ + 0.7827717662 * m_ - 0.8086757660 * s_,
    )


def compute_png_lqip(data: bytes):
    """Compute a Lean Rada 20-bit signed integer Oklab 3x2 LQIP from a PNG byte buffer."""
    if len(data) < 33 or data[:8] != b'\x89PNG\r\n\x1a\n':
        return None
    pos = 8
    w = h = bit_depth = color_type = interlace = 0
    idat = bytearray()
    plte = None
    while pos + 8 <= len(data):
        length, ctype = struct.unpack('>I4s', data[pos:pos + 8])
        chunk = data[pos + 8:pos + 8 + length]
        pos += 12 + length
        if ctype == b'IHDR' and length >= 13:
            w, h, bit_depth, color_type, _, _, interlace = struct.unpack('>IIBBBBB', chunk[:13])
        elif ctype == b'PLTE':
            plte = chunk
        elif ctype == b'IDAT':
            idat.extend(chunk)
        elif ctype == b'IEND':
            break
    bpp = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}.get(color_type)
    if not w or not h or bit_depth != 8 or interlace != 0 or not bpp or not idat:
        return None
    try:
        raw = zlib.decompress(bytes(idat))
    except zlib.error:
        return None
    stride = w * bpp
    if len(raw) < h * (stride + 1):
        return None
    sums = [[0.0, 0.0, 0.0, 0] for _ in range(6)]
    prev = bytearray(stride)
    row_step = max(1, h // 48)
    col_step = max(1, w // 48)
    for y in range(h):
        row_start = y * (stride + 1)
        ftype = raw[row_start]
        row = bytearray(raw[row_start + 1:row_start + 1 + stride])
        if ftype == 1:
            for i in range(bpp, stride):
                row[i] = (row[i] + row[i - bpp]) & 0xff
        elif ftype == 2:
            for i in range(stride):
                row[i] = (row[i] + prev[i]) & 0xff
        elif ftype == 3:
            for i in range(stride):
                left = row[i - bpp] if i >= bpp else 0
                row[i] = (row[i] + ((left + prev[i]) >> 1)) & 0xff
        elif ftype == 4:
            for i in range(stride):
                a = row[i - bpp] if i >= bpp else 0
                b = prev[i]
                c = prev[i - bpp] if i >= bpp else 0
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pr = a if (pa <= pb and pa <= pc) else (b if pb <= pc else c)
                row[i] = (row[i] + pr) & 0xff
        prev = row
        if y % row_step != 0:
            continue
        cy = 0 if y * 2 < h else 1
        for x in range(0, w, col_step):
            cx = min(2, (x * 3) // w)
            off = x * bpp
            if color_type in (2, 6):
                r, g, b = row[off], row[off + 1], row[off + 2]
            elif color_type == 3 and plte and row[off] * 3 + 2 < len(plte):
                idx = row[off] * 3
                r, g, b = plte[idx], plte[idx + 1], plte[idx + 2]
            else:
                r = g = b = row[off]
            cell = sums[cy * 3 + cx]
            cell[0] += r
            cell[1] += g
            cell[2] += b
            cell[3] += 1
    avg_l = avg_a = avg_b = 0.0
    cell_l = []
    for r, g, b, count in sums:
        n = max(1, count)
        l_val, a_val, b_val = _rgb_to_oklab(r / n, g / n, b / n)
        cell_l.append(l_val)
        avg_l += l_val
        avg_a += a_val
        avg_b += b_val
    avg_l /= 6.0
    avg_a /= 6.0
    avg_b /= 6.0
    clamp = lambda v, lo, hi: max(lo, min(hi, int(round(v))))
    ll = clamp((avg_l - 0.12) / 0.80 * 3, 0, 3)
    aaa = clamp((avg_a + 0.35) / 0.70 * 7, 0, 7)
    bbb = clamp((avg_b + 0.35) / 0.70 * 7, 0, 7)
    cs = [clamp(lv * 3, 0, 3) for lv in cell_l]
    packed = (
        (cs[0] << 18) | (cs[1] << 16) | (cs[2] << 14) |
        (cs[3] << 12) | (cs[4] << 10) | (cs[5] << 8) |
        (ll << 6) | (aaa << 3) | bbb
    )
    return packed - 524288


def runtime_data(data, lqip_by_src=None):
    """Return a lean copy of validated journey data: strip build-only provenance/sha and version image URLs."""
    lqip_by_src = lqip_by_src or {}
    screens = {}
    for key, screen in data['screens'].items():
        variants = {}
        for theme, v in screen['variants'].items():
            version = v['sha256'][:10]
            variant = {'src': f"{v['src']}?v={version}", 'width': v['width'], 'height': v['height']}
            lqip = v.get('lqip') if type(v.get('lqip')) is int else lqip_by_src.get(v['src'])
            if type(lqip) is int and -524288 <= lqip <= 524287:
                variant['lqip'] = lqip
            variants[theme] = variant
        entry = {k: v for k, v in screen.items() if k != 'variants'}
        entry['variants'] = variants
        screens[key] = entry
    return {**data, 'screens': screens}


def opening_preloads(data, theme='light', limit=3):
    """Select above-the-fold screenshots for Round-Trip-1 <link rel=preload>."""
    candidates = []
    for node in data['graph']['nodes']:
        if node['kind'] != 'screen':
            continue
        if node['x'] < 1400 and node['y'] < 900:
            src = data['screens'][node['screen']]['variants'].get(theme, {}).get('src')
            if src:
                candidates.append((node['x'] + node['y'], src))
    candidates.sort(key=lambda item: item[0])
    seen, urls = set(), []
    for _, src in candidates:
        if src not in seen:
            seen.add(src)
            urls.append(src)
        if len(urls) >= limit:
            break
    return urls


def build(source, output):
    source, output = source.resolve(), output.resolve()
    data = json.loads(source.read_text(encoding='utf-8'))
    files = validate(data, source.parent)
    require(not output.is_relative_to(RUNTIME), 'Export outside the framework source directory')
    output.mkdir(parents=True, exist_ok=True)
    lqip_by_src = {}
    for src, image in files.items():
        target = output / src
        require(target.resolve().is_relative_to(output), 'Output asset escapes export directory')
        target.parent.mkdir(parents=True, exist_ok=True)
        if image != target.resolve():
            shutil.copyfile(image, target)
        if image.suffix.lower() == '.png':
            lqip = compute_png_lqip(image.read_bytes())
            if lqip is not None:
                lqip_by_src[str(src).replace('\\', '/')] = lqip
    def versioned(name):
        return name + '?v=' + hashlib.sha256((output / name).read_bytes()).hexdigest()[:12]

    shutil.copyfile(RUNTIME / FONT_FILE, output / FONT_FILE)
    font_href = versioned(FONT_FILE)
    css_text = (RUNTIME / 'journey.css').read_text(encoding='utf-8').replace(f'url("{FONT_FILE}")', f'url("{font_href}")')
    (output / 'journey.css').write_text(minify_css(css_text), encoding='utf-8')
    (output / 'journey.js').write_text(minify_js((RUNTIME / 'journey.js').read_text(encoding='utf-8')), encoding='utf-8')
    lean = runtime_data(data, lqip_by_src)
    # External scripts and DOM serialization keep content out of inline HTML parsing.
    script = 'journey-data.js'
    (output / script).write_text('window.JOURNEY = ' + json.dumps(lean, ensure_ascii=False, separators=(',', ':'), allow_nan=False) + ';\n', encoding='utf-8')
    root = ET.Element('html', {'lang': 'en'})
    head = ET.SubElement(root, 'head')
    ET.SubElement(head, 'meta', {'charset': 'utf-8'})
    ET.SubElement(head, 'meta', {'name': 'viewport', 'content': 'width=device-width,initial-scale=1'})
    ET.SubElement(head, 'title').text = data['title']
    ET.SubElement(head, 'link', {'rel': 'icon', 'href': 'data:,'})
    dark_preloads = opening_preloads(lean, 'dark')
    safe_dark = json.dumps(dark_preloads, separators=(',', ':')).replace('<', '\\u003c')
    init_script = ET.SubElement(head, 'script', {'data-theme-init': ''})
    init_script.text = (
        "(function(){try{var t=localStorage.getItem('journey-theme')==='dark'?'dark':'light';"
        "document.documentElement.dataset.theme=t;"
        f"if(t==='dark'){{for(var h of {safe_dark}){{var l=document.createElement('link');"
        "l.rel='preload';l.as='image';l.fetchPriority='high';l.href=h;document.head.appendChild(l);}}"
        "}catch(e){}})();"
    )

    css_href = versioned('journey.css')
    data_href = versioned(script)
    js_href = versioned('journey.js')
    ET.SubElement(head, 'link', {'rel': 'preload', 'href': font_href, 'as': 'font', 'type': 'font/woff2', 'crossorigin': ''})
    ET.SubElement(head, 'link', {'rel': 'stylesheet', 'href': css_href})
    ET.SubElement(head, 'link', {'rel': 'preload', 'href': data_href, 'as': 'script'})
    ET.SubElement(head, 'link', {'rel': 'preload', 'href': js_href, 'as': 'script'})
    for image_href in opening_preloads(lean, 'light'):
        ET.SubElement(head, 'link', {'rel': 'preload', 'href': image_href, 'as': 'image', 'fetchpriority': 'high'})
    body = ET.SubElement(root, 'body')
    main = ET.SubElement(body, 'main', {'id': 'journey', 'class': 'is-loading'})
    loader = ET.SubElement(main, 'div', {'class': 'journey-loader', 'role': 'status', 'aria-live': 'polite'})
    loader_header = ET.SubElement(loader, 'header', {'class': 'journey-header'})
    loader_title = ET.SubElement(loader_header, 'div', {'class': 'journey-title'})
    ET.SubElement(loader_title, 'p', {'class': 'loader-label'}).text = 'Loading journey...'
    ET.SubElement(loader_title, 'span', {'class': 'loader-progress'}).text = '0%'
    ET.SubElement(body, 'noscript').text = 'Enable JavaScript to view this journey'
    for href in (data_href, js_href):
        ET.SubElement(body, 'script', {'src': href, 'defer': ''})
    document = minidom.parseString(ET.tostring(root, encoding='utf-8'))
    # HTML script elements need explicit closing tags even when empty.
    for element in document.getElementsByTagName('script'):
        element.appendChild(document.createTextNode(''))
    html_output = '<!DOCTYPE html>' + document.documentElement.toxml()
    (output / 'index.html').write_bytes(html_output.encode('utf-8'))
    manifest = {'journey': data['id'], 'inputSHA256': hashlib.sha256(source.read_bytes()).hexdigest(),
                'frameworkSHA256': {name: hashlib.sha256((RUNTIME / name).read_bytes()).hexdigest() for name in ('build.py', 'journey.js', 'journey.css', FONT_FILE)},
                'screenshots': len(files)}
    (output / 'build-manifest.json').write_text(json.dumps(manifest, indent=2) + '\n', encoding='utf-8')
    print(f"Built {data['id']}: {len(files)} verified captures → {output / 'index.html'}")


def serve_export(directory: Path, host: str = '127.0.0.1', port: int = 43192):
    """Serve a built static export over local HTTP until interrupted."""
    handler = partial(SimpleHTTPRequestHandler, directory=str(directory))
    server = ThreadingHTTPServer((host, port), handler)
    actual_host, actual_port = server.server_address[:2]
    print(f'Previewing at http://{actual_host}:{actual_port}', flush=True)
    print('Press Ctrl+C to stop.', flush=True)
    prev_term = signal.getsignal(signal.SIGTERM)
    def _handle_term(_signum, _frame):
        raise KeyboardInterrupt()
    signal.signal(signal.SIGTERM, _handle_term)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        signal.signal(signal.SIGTERM, prev_term)
        server.server_close()


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('journey', type=Path, help='Journey JSON; asset paths are relative to this file')
    parser.add_argument('-o', '--output', type=Path, help='Dedicated generated review directory (required unless --validate or --serve is set)')
    parser.add_argument('--validate', action='store_true', help='Validate journey structure, assets, provenance, and SHA-256 without exporting')
    parser.add_argument('--serve', action='store_true', help='Build and serve locally over HTTP (uses a temporary folder unless --output is also provided)')
    parser.add_argument('-p', '--port', type=int, default=43192, help='Port for --serve (default: 43192)')
    parser.add_argument('-H', '--host', default='127.0.0.1', help='Bind address for --serve (default: 127.0.0.1)')
    args = parser.parse_args()
    try:
        if args.validate:
            source = args.journey.resolve()
            data = json.loads(source.read_text(encoding='utf-8'))
            files = validate(data, source.parent)
            branch_count = len(data.get('branches', []))
            print(f"Valid {data['id']}: {len(files)} verified captures, {len(data['graph']['nodes'])} main nodes, {branch_count} branches")
        elif args.serve:
            if not (0 <= args.port <= 65535):
                raise ValueError(f'Invalid port: {args.port}')
            if args.output:
                build(args.journey, args.output)
                serve_export(args.output.resolve(), host=args.host, port=args.port)
            else:
                with tempfile.TemporaryDirectory(prefix='ui-journey-review-') as tmp:
                    out_dir = Path(tmp)
                    build(args.journey, out_dir)
                    serve_export(out_dir, host=args.host, port=args.port)
        else:
            if not args.output:
                parser.error('--output is required unless --validate or --serve is passed')
            build(args.journey, args.output)
    except (ValueError, KeyError, TypeError, OSError) as error:
        parser.exit(1, f'Cannot build journey: {error}\n')
