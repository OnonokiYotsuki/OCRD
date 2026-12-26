"""Cuts the part of Microsoft's `windows` crate that this program uses out of the crate's source and
writes it to crates/windows/src/bindings.rs.

The complete crate needs well over a gigabyte of memory to compile; the slice needs next to nothing.
Everything keeps its path, so code can be written against the documentation of the full crate.
Run it again after using a new function, type, constant or method:

    python tools/slice_windows.py <folder of the unpacked windows crate, e.g. ~/.cargo/registry/src/*/windows-0.101.0>
"""
import collections, pathlib, re, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
CRATE = pathlib.Path(sys.argv[1]) / "src" / "Windows"

text = "\n".join(p.read_text("utf-8") for d in ("crates", "apps") for p in (ROOT / d).rglob("*.rs") if "windows" not in p.relative_to(ROOT).parts)
text = re.sub(r"//[^\n]*", "", text)
WORDS = set(re.findall(r"\b[A-Za-z_]\w*\b", text))
USED_MODULES = {m.strip(":") for m in re.findall(r"windows::((?:[A-Z]\w*::)+)", text)}

NAME = re.compile(r"(?:(?:pub )?(?:const|struct|union|type|unsafe extern \"system\" fn|unsafe fn|fn|trait|static) (\w+)|pub use [^;]*?(\w+);|windows_core::imp::define_(?:winrt_)?interface!\(\s*(\w+))")
OWNER = re.compile(r"(?:unsafe )?impl(?:<[^{]*?>)? (?:.+? for )?&?(?:'\w+ )?(\w+)(?:<.*?>)?\s*(?:\{|where|$)|windows_core::imp::(?:interface|required)_hierarchy!\(\s*(\w+)")


def cfg(line):
    """Drops features from a cfg attribute; None means the item is for a missing feature."""
    if "feature" not in line:
        return line
    if re.search(r"not\((?:(?:all|any)\()?feature", line):
        return None
    line = re.sub(r'(?:all|any)\((?:feature = "\w+"(?:, )?)+\)', "", re.sub(r"\s+", " ", line))
    line = re.sub(r'feature = "\w+"', "", line)
    line = re.sub(r"(?:, )+(?=\))|(?<=\()(?:, )+", "", re.sub(r"(?:, ){2,}", ", ", line))
    return "" if re.fullmatch(r"\s*#\[cfg\((?:all\(\))?\)\]", line) else line


def blocks(lines, indent):
    """Splits formatted source into items: attributes, a head, everything indented deeper, a tail."""
    pad, item, attributes = " " * indent, [], True
    for line in lines:
        flush = line.startswith(pad) and line[indent:indent + 1] not in (" ", "")
        item.append(line)
        body = line[indent:]
        if attributes and body.startswith("#["):
            continue
        attributes = False
        if flush and (body[0] in "})" and not body.endswith("{") or body.endswith((";", ",")) and body[0] not in "})" or body.endswith("{}")):
            yield item
            item, attributes = [], True
    assert not item, item


def prune(lines):
    """Applies cfg attributes inside an item, dropping what belongs to missing features."""
    out, skip = [], None
    for line in lines:
        depth = len(line) - len(line.lstrip())
        if skip is not None:
            if depth == skip and line.endswith((",", ";", "}", "})")) and not line.lstrip().startswith("#["):
                skip = None
            continue
        if "#[cfg(" in line:
            line = cfg(line)
            if line is None:
                skip = depth
                continue
        if line:
            out.append(line)
    return out


Item = collections.namedtuple("Item", "module name lines")
modules, items = {}, collections.defaultdict(list)


def load(module):
    """Reads one namespace on demand; returns the names it defines."""
    if module in modules:
        return modules[module]
    path = CRATE.joinpath(*module.split("::"), "mod.rs")
    names = modules[module] = set()
    if not path.is_file():
        return names
    source = path.read_text("utf-8").splitlines()
    for block in blocks(source, 0):
        head = next(i for i, l in enumerate(block) if not l.startswith("#["))
        block = [cfg(l) if "#[cfg(" in l else l for l in block[:head]] + block[head:]
        if None in block:
            continue
        line = " ".join(l.strip() for l in block[head:head + 2])
        if line.startswith("pub mod"):
            continue
        name, owner = NAME.match(line), OWNER.match(line)
        assert name or owner, line
        key = next(g for g in (name or owner).groups() if g)
        # Needed only to implement interfaces in Rust.
        if key.endswith("_Impl") or line.startswith(f"impl {key} {{") and key.endswith("_Vtbl") or re.match(r"impl<.*_Impl", line):
            continue
        if name:
            names.add(key)
        items[module, key].append(Item(module, key, [l for l in block if l != ""]))
    return names


def references(module, code):
    """Items of the crate that a piece of code mentions."""
    for path in re.findall(r"(?:super::)*(?:\w+::)*\w+", re.sub(r'"[^"]*"', "", code)):
        parts, base = path.split("::"), module.split("::")
        while parts[0] == "super":
            parts.pop(0)
            base.pop()
        # The last parts may be an associated constant or function: try every split.
        for n in range(len(parts), 0, -1):
            where = "::".join(base + parts[: n - 1])
            if where and parts[n - 1] in load(where):
                yield where, parts[n - 1]
                break


kept, slots, methods, queue = set(), set(), {}, []


def want(key):
    if key not in kept:
        kept.add(key)
        queue.append(key)


for module in sorted(USED_MODULES):
    for name in sorted(load(module) & WORDS):
        want((module, name))

while queue:
    module, name = queue.pop()
    for n, item in enumerate(items[module, name]):
        lines = item.lines
        head = next(l for l in lines if not l.startswith("#["))
        if head == f"impl {name} {{" and any(l.startswith("    pub ") and "fn " in l for l in lines):
            parts = [(re.search(r"\bfn (\w+)", " ".join(b)), [cfg(l) if "#[cfg(" in l else l for l in b]) for b in blocks(lines[lines.index(head) + 1 : -1], 4)]
            parts = [(m and m[1], b) for m, b in parts if None not in b]
            # What the program calls, and the private helpers those methods use.
            chosen = {m for m, _ in parts if m is None or m in WORDS}
            while more := {m for m, _ in parts if m not in chosen and any(re.search(rf"\bSelf::{m}\b", "\n".join(b)) for k, b in parts if k in chosen)}:
                chosen |= more
            lines = lines[: lines.index(head) + 1] + [l for m, b in parts if m in chosen for l in b if l] + ["}"]
            slots.update(re.findall(r"vtable\(\w+\)\.(\w+)\)", "\n".join(lines)))
        elif not (name.endswith("_Vtbl") and head.startswith("pub struct")):
            lines = prune(lines)
        if name.endswith("_Vtbl") and head.startswith("pub struct"):
            methods[module, name, n] = lines
            for base in [l for l in lines if "base__" in l]:
                [want(r) for r in references(module, base)]
            continue
        items[module, name][n] = Item(module, name, lines)
        for r in references(module, "\n".join(lines)):
            want(r)
    if not queue:
        # Tables of methods come last: only now is it known which entries are called.
        for (m, k, n), lines in list(methods.items()):
            out = []
            start = lines.index(next(l for l in lines if l.startswith("pub struct")))
            for b in blocks(lines[start + 1 : -1], 4):
                b = [cfg(l) if "#[cfg(" in l else l for l in b]
                if None in b:
                    continue
                field = re.search(r"^    (?:pub )?(\w+):", "\n".join(l for l in b if l and "#[" not in l))[1]
                out += [l for l in b if l] if field in slots or field == "base__" else [f"    {field}: usize,"]
            items[m, k][n] = Item(m, k, lines[: start + 1] + out + ["}"])
            for r in references(m, "\n".join(out)):
                want(r)

tree = lambda: collections.defaultdict(tree)
root = tree()
for module, name in kept:
    node = root
    for part in module.split("::"):
        node = node[part]


def write(node, path, out, depth):
    pad = "    " * depth
    for name in sorted(n for m, n in kept if m == path):
        for item in items[path, name]:
            out += [pad + l for l in item.lines]
    for child in sorted(node):
        out.append(f"{pad}pub mod {child} {{")
        write(node[child], f"{path}::{child}" if path else child, out, depth + 1)
        out.append(pad + "}")


out = ["// Cut out of the `windows` crate by tools/slice_windows.py. Do not edit.", "// Copyright (c) Microsoft Corporation, MIT or Apache-2.0."]
write(root, "", out, 0)
target = ROOT / "crates" / "windows" / "src" / "bindings.rs"
target.parent.mkdir(parents=True, exist_ok=True)
target.write_text("\n".join(out) + "\n", "utf-8", newline="\n")
print(f"{len(kept)} items, {len(out)} lines")
