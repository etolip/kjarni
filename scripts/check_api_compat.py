#!/usr/bin/env python3
"""Fails when the C API or the Go binding changes incompatibly since a release.

Compares `crates/kjarni-ffi/include/kjarni.h` and the Go binding's exported
functions and types at a git ref (the latest release tag by default) with the
working tree.

Breaks:
- a C function or callback type removed, or its signature changed;
- a C struct removed, or a field removed, renamed, retyped or reordered;
- a C enum removed, or a value removed or renumbered;
- a Go exported function, method or type removed, or a function's or
  method's signature changed.

Additions pass: new functions, types, enum values, and struct fields at the
end. A field added at the end is reported, since a C or C++ program that
swaps in the new library without recompiling passes the struct one field
short. So is a field added in what was padding, where the struct keeps its
size and every other field its offset on the 64-bit targets the library is
built for: a program built against the old header reads it as before.

A deliberate break passes with `--allow-breaking` (CI sets it when the pull
request has the `breaking` label) and an entry under Unreleased in
CHANGELOG.md whose text starts with `**Breaking`.

    python3 scripts/check_api_compat.py            # against the latest tag
    python3 scripts/check_api_compat.py --base v0.8.8
"""

import argparse
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = "crates/kjarni-ffi/include/kjarni.h"
GO_DIR = "crates/kjarni-ffi/bindings/go"


def squash(text):
    return re.sub(r"\s+", " ", text).strip()


def strip_c(text):
    text = re.sub(r"/\*.*?\*/", " ", text, flags=re.S)
    text = re.sub(r"//[^\n]*", " ", text)
    return "\n".join(l for l in text.splitlines() if not l.lstrip().startswith("#"))


def declarations(text):
    """Top-level C declarations, each up to its `;` outside braces."""
    text = re.sub(r'extern\s+"C"\s*\{', " ", strip_c(text))
    out, depth, cur = [], 0, []
    for ch in text:
        cur.append(ch)
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth = max(depth - 1, 0)
            if depth == 0 and not "".join(cur).strip("} \n"):
                cur = []  # the brace closing `extern "C"`
        elif ch == ";" and depth == 0:
            out.append(squash("".join(cur)))
            cur = []
    return [d for d in out if d != ";"]


def norm_params(params):
    """Parameter types and names, with spacing around `*` and `,` evened out."""
    params = re.sub(r"\s*\*\s*", " *", params)
    params = re.sub(r"\s*,\s*", ", ", params)
    return squash(params)


def parse_c(text):
    """{"functions", "callbacks", "structs", "enums"} of a header."""
    api = {"functions": {}, "callbacks": {}, "structs": {}, "enums": {}}
    for d in declarations(text):
        if m := re.match(r"typedef enum (\w+) \{(.*)\}\s*\w+\s*;$", d):
            values, nxt = {}, 0
            for item in filter(None, (s.strip() for s in m[2].split(","))):
                name, _, value = item.partition("=")
                nxt = int(value.strip(), 0) if value.strip() else nxt
                values[name.strip()] = nxt
                nxt += 1
            api["enums"][m[1]] = values
        elif m := re.match(r"typedef struct (\w+) \{(.*)\}\s*\w+\s*;$", d):
            fields = [norm_params(f) for f in m[2].split(";") if f.strip()]
            api["structs"][m[1]] = fields
        elif re.match(r"typedef struct \w+ \w+\s*;$", d):
            continue  # opaque handle
        elif m := re.match(r"typedef (.+?)\(\s*\*\s*(\w+)\s*\)\s*\((.*)\)\s*;$", d):
            api["callbacks"][m[2]] = f"{norm_params(m[1])} ({norm_params(m[3])})"
        elif m := re.match(r"(.+?)\b(\w+)\s*\((.*)\)\s*;$", d):
            api["functions"][m[2]] = f"{norm_params(m[1])} ({norm_params(m[3])})"
    if not api["functions"] or not api["structs"] or not api["enums"]:
        raise ValueError("found no functions, structs or enums; the header's layout changed")
    return api


def parse_go(files):
    """Exported Go functions and methods with their signatures, and types."""
    funcs, types = {}, set()
    for text in files:
        text = re.sub(r"/\*.*?\*/", " ", text, flags=re.S)
        for line in text.splitlines():
            if m := re.match(r"func (\(\s*\w*\s*\*?(\w+)\s*\)\s*)?([A-Z]\w*)\s*(\(.*)\{\s*$", line):
                recv = m[2]
                if recv and not recv[0].isupper():
                    continue
                name = f"{recv}.{m[3]}" if recv else m[3]
                funcs[name] = squash(m[4])
            elif m := re.match(r"type ([A-Z]\w*)\b", line):
                types.add(m[1])
    if not funcs:
        raise ValueError("found no exported Go functions; the binding's layout changed")
    return {"funcs": funcs, "types": types}


# Sizes of C scalar types on the 64-bit targets the library is built for;
# each is aligned to its size.
SCALARS = {
    "bool": 1, "char": 1, "int8_t": 1, "uint8_t": 1, "int16_t": 2, "uint16_t": 2,
    "int": 4, "int32_t": 4, "uint32_t": 4, "float": 4,
    "int64_t": 8, "uint64_t": 8, "double": 8, "size_t": 8, "uintptr_t": 8, "intptr_t": 8,
}


def size_align(ctype, api):
    """(size, alignment) of a C type on a 64-bit target, or None if not known."""
    if "*" in ctype:
        return 8, 8
    t = squash(ctype.replace("const ", ""))
    if t.startswith("enum ") or t in api["enums"]:
        return 4, 4
    if t in SCALARS:
        return SCALARS[t], SCALARS[t]
    if t in api["callbacks"]:
        return 8, 8
    name = t.removeprefix("struct ")
    if name in api["structs"]:
        laid = layout(api["structs"][name], api)
        return laid and (laid[1], laid[2])
    return None


def layout(fields, api):
    """(offset of each field, size, alignment) of a struct, or None."""
    offsets, at, align = [], 0, 1
    for field in fields:
        m = re.match(r"(.+?)\s*\b\w+$", field)
        known = m and size_align(m[1], api)
        if not known:
            return None
        size, a = known
        at = -(-at // a) * a
        offsets.append(at)
        at += size
        align = max(align, a)
    return offsets, -(-at // align) * align, align


def added_in_padding(fields, now, old_api, new_api):
    """The fields of `now` not in `fields`, if they only fill what was padding:
    the old fields in their order, each at its old offset, and the size as it
    was. None otherwise."""
    it = iter(range(len(now)))
    places = [next((i for i in it if now[i] == f), None) for f in fields]
    if None in places:
        return None
    before, after = layout(fields, old_api), layout(now, new_api)
    if not before or not after or before[1] != after[1]:
        return None
    if [after[0][i] for i in places] != before[0]:
        return None
    return [f for i, f in enumerate(now) if i not in places]


def compare_c(old, new):
    breaks, notes = [], []
    for kind in ("functions", "callbacks"):
        for name, sig in old[kind].items():
            if name not in new[kind]:
                breaks.append(f"C {kind[:-1]} {name} was removed")
            elif new[kind][name] != sig:
                breaks.append(f"C {kind[:-1]} {name} changed: {sig} -> {new[kind][name]}")
    for name, values in old["enums"].items():
        if name not in new["enums"]:
            breaks.append(f"C enum {name} was removed")
            continue
        for v, n in values.items():
            if v not in new["enums"][name]:
                breaks.append(f"C enum value {name}::{v} was removed")
            elif new["enums"][name][v] != n:
                breaks.append(f"C enum value {name}::{v} changed from {n} to {new['enums'][name][v]}")
    for name, fields in old["structs"].items():
        if name not in new["structs"]:
            breaks.append(f"C struct {name} was removed")
            continue
        now = new["structs"][name]
        padding = now[: len(fields)] != fields and added_in_padding(fields, now, old, new)
        if padding:
            notes.append(
                f"C struct {name} gained fields in what was padding ({', '.join(padding)}): "
                "its size and every other field's offset are as they were"
            )
        elif now[: len(fields)] != fields:
            breaks.append(
                f"C struct {name}: fields removed, renamed, retyped or reordered: "
                f"{fields} -> {now}"
            )
        elif len(now) > len(fields):
            notes.append(
                f"C struct {name} gained fields at the end ({', '.join(now[len(fields):])}): "
                "a C or C++ program must be recompiled before it uses the new library"
            )
    return breaks, notes


def compare_go(old, new):
    breaks = []
    for name, sig in old["funcs"].items():
        if name not in new["funcs"]:
            breaks.append(f"Go func {name} was removed")
        elif new["funcs"][name] != sig:
            breaks.append(f"Go func {name} changed: {sig} -> {new['funcs'][name]}")
    breaks += [f"Go type {t} was removed" for t in sorted(old["types"] - new["types"])]
    return breaks


def git(*args):
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True, text=True).stdout


def go_files_at(ref):
    names = git("ls-tree", "--name-only", ref, f"{GO_DIR}/").split()
    return [git("show", f"{ref}:{n}") for n in names if n.endswith(".go") and not n.endswith("_test.go")]


def go_files_now():
    return [p.read_text() for p in sorted((ROOT / GO_DIR).glob("*.go")) if not p.name.endswith("_test.go")]


def changelog_has_breaking(text):
    m = re.search(r"^## Unreleased\s*$(.*?)(?=^## )", text, flags=re.S | re.M)
    return bool(m and re.search(r"^- \*\*Breaking", m[1], flags=re.M))


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--base", help="git ref to compare with (default: the latest tag)")
    ap.add_argument("--allow-breaking", action="store_true", help="the PR has the `breaking` label")
    ap.add_argument(
        "--changelog-only",
        action="store_true",
        help="only report whether CHANGELOG.md lists a Breaking entry under Unreleased",
    )
    args = ap.parse_args(argv)
    if args.changelog_only:
        return 0 if changelog_has_breaking((ROOT / "CHANGELOG.md").read_text()) else 1
    base = args.base or git("describe", "--tags", "--abbrev=0").strip()

    breaks, notes = compare_c(parse_c(git("show", f"{base}:{HEADER}")), parse_c((ROOT / HEADER).read_text()))
    breaks += compare_go(parse_go(go_files_at(base)), parse_go(go_files_now()))

    print(f"API compared with {base}")
    for n in notes:
        print(f"note: {n}")
    if not breaks:
        print("no incompatible changes")
        return 0
    for b in breaks:
        print(f"BREAK: {b}")
    if args.allow_breaking and changelog_has_breaking((ROOT / "CHANGELOG.md").read_text()):
        print("allowed: the PR has the `breaking` label and CHANGELOG.md lists a Breaking entry")
        return 0
    print(
        "\nThese changes break programs and bindings built against the last release.\n"
        "Make them additive, or, if the break is deliberate, add the `breaking` label\n"
        "to the PR and an entry starting with **Breaking under Unreleased in CHANGELOG.md."
    )
    return 1


if __name__ == "__main__":
    sys.exit(main())
