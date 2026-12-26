"""Prepares the text recognition models in `models/`.

Downloads the official PP-OCRv6 "small" models by PaddlePaddle (Apache-2.0), checks them, stores
their weights in half precision, which halves the size, and writes the character list.

    python tools/models.py [folder with the downloaded originals]
"""
import hashlib, os, re, struct, sys, urllib.request

HOME = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'models')
FILES = {
    'find': ('PP-OCRv6_small_det_onnx', 'd73e0058b7a8086b'),
    'read': ('PP-OCRv6_small_rec_onnx', '5435fd747c9e0efe'),
}


def fetch(repo, name, source):
    if source:
        with open(os.path.join(source, repo.removeprefix('PP-OCRv6_').removesuffix('_onnx'), name), 'rb') as f:
            return f.read()
    with urllib.request.urlopen(f'https://huggingface.co/PaddlePaddle/{repo}/resolve/main/{name}') as r:
        return r.read()


def varint(b, i):
    n = s = 0
    while True:
        n |= (b[i] & 127) << s
        s += 7
        i += 1
        if b[i - 1] < 128:
            return n, i


def number(n):
    out = bytearray()
    while n > 127:
        out.append(n & 127 | 128)
        n >>= 7
    return bytes(out + bytes([n]))


def fields(b):
    """Yields (field number, wire type, value, raw bytes) of a protobuf message."""
    i = 0
    while i < len(b):
        start = i
        tag, i = varint(b, i)
        kind = tag & 7
        if kind == 0:
            v, i = varint(b, i)
        elif kind == 2:
            n, i = varint(b, i)
            v, i = b[i:i + n], i + n
        else:
            n = 4 if kind == 5 else 8
            v, i = b[i:i + n], i + n
        yield tag >> 3, kind, v, b[start:i]


def message(number_, body):
    return number(number_ << 3 | 2) + number(len(body)) + body


def tensor(b):
    """Turns a large 32-bit float tensor into a 16-bit one."""
    parts = list(fields(b))
    kind = next((v for n, _, v, _ in parts if n == 2), 0)
    raw = next((v for n, _, v, _ in parts if n == 9), b'')
    if kind != 1 or len(raw) < 256:
        return b
    values = struct.unpack(f'<{len(raw) // 4}f', raw)
    half = struct.pack(f'<{len(values)}e', *(max(-65504.0, min(65504.0, v)) for v in values))
    out = b''.join(r for n, _, _, r in parts if n not in (2, 9))
    return out + number(2 << 3) + number(10) + message(9, half)


def rewrite(b, path):
    """Applies `tensor` to every tensor below the given chain of fields."""
    if not path:
        return tensor(b)
    out = []
    for n, kind, v, raw in fields(b):
        steps = [p[1:] for p in path if p[0] == n] if kind == 2 else []
        out.append(message(n, rewrite(v, [s for s in steps if s])) if any(steps) else message(n, tensor(v)) if steps else raw)
    return b''.join(out)


def main():
    source = sys.argv[1] if len(sys.argv) > 1 else None
    os.makedirs(HOME, exist_ok=True)
    for name, (repo, digest) in FILES.items():
        b = fetch(repo, 'inference.onnx', source)
        assert hashlib.sha256(b).hexdigest().startswith(digest), f'{repo} is not the expected file'
        # Weights: graph (7) > initializer (5), and graph > node (1) > attribute (5) > tensor (5).
        small = rewrite(b, [(7, 5), (7, 1, 5, 5)])
        with open(os.path.join(HOME, name + '.onnx'), 'wb') as f:
            f.write(small)
        print(f'{name}.onnx  {len(b)} -> {len(small)} bytes')
    y = fetch(FILES['read'][0], 'inference.yml', source).decode('utf-8')
    keys = []
    for line in y[y.index('character_dict:'):].split('\n')[1:]:
        if not line.startswith('  - '):
            break
        k = line[4:]
        if k[:1] == "'" and k[-1:] == "'" and len(k) > 1:
            k = k[1:-1].replace("''", "'")
        elif k[:1] == '"':
            k = re.sub(r'\\u([0-9a-fA-F]{4})|\\U([0-9a-fA-F]{8})|\\x([0-9a-fA-F]{2})|\\(.)', lambda m: chr(int(m[1] or m[2] or m[3], 16)) if m[1] or m[2] or m[3] else m[4], k[1:-1])
        keys.append(k)
    with open(os.path.join(HOME, 'keys.txt'), 'w', encoding='utf-8', newline='\n') as f:
        f.write('\n'.join(keys) + '\n')
    print(f'keys.txt  {len(keys)} characters')


main()
