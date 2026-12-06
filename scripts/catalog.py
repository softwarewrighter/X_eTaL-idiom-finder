#!/usr/bin/env -S uv run --no-project python3
"""The idiom catalog (catalog/idioms.xtln, docs/catalog.md): check it, or
run one idiom with the pinned X_eTaL.

  scripts/catalog.py check        # the catalog's rules, every example run, canonical form
  scripts/catalog.py run ID       # one idiom's program, output and type (a reg-rs baseline)
  scripts/catalog.py ids          # the ids of the idioms that run (status verified)
  scripts/catalog.py --self-test  # the checks on samples

The catalog is read through `xetal data --json` (the .xtln reader, which
runs nothing). An idiom runs as `INPUT; XETAL` (or `XETAL` alone) with
`xetal eval --ascii`, X_eTaL-libraries on XETAL_PATH; its type is the
last line of `xetal type`. Exit status: 0, or 1 with each problem named.
"""
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CATALOG = ROOT / "catalog" / "idioms.xtln"
XETAL = Path(os.environ.get("XETAL_BIN", ROOT / "bin" / "xetal"))
KINDS = ("xtl", "xtlm")
STATUSES = ("verified", "shown", "not-applicable")
FIELDS = ("name", "kind", "category", "tags", "summary", "input", "xetal", "output",
          "type", "source", "status", "reason")
REQUIRED = ("name", "kind", "category", "tags", "summary", "source", "status")
ENTRIES = ("idioms", "idiomNames", "languages", "languageNames", "entry", "counterparts")


def env():
    """The environment xetal runs in: X_eTaL-libraries on XETAL_PATH."""
    if not XETAL.exists():
        subprocess.run([str(ROOT / "scripts" / "xetal.sh")], check=True, stdout=subprocess.DEVNULL)
    libs = ROOT / "work" / "libraries" / "libs"
    if not libs.is_dir():
        subprocess.run([str(ROOT / "scripts" / "libraries.sh")], check=True, stdout=subprocess.DEVNULL)
    dirs = sorted(str(d) for d in libs.glob("*/src") if d.is_dir())
    return dict(os.environ, XETAL_PATH=":".join(dirs))


def load():
    p = subprocess.run([str(XETAL), "data", "--json", str(CATALOG)], capture_output=True, text=True, env=env())
    if p.returncode:
        sys.exit(f"catalog: {CATALOG.relative_to(ROOT)} does not read:\n{p.stdout}{p.stderr}")
    return json.loads(p.stdout)


def program(fields):
    inp, src = fields.get("input", ""), fields.get("xetal", "")
    return f"{inp}; {src}" if inp else src


def run(fields):
    """(output, type, error) of an idiom's program under the pinned xetal."""
    prog, e = program(fields), env()
    p = subprocess.run([str(XETAL), "eval", "--ascii", "-e", prog], capture_output=True, text=True, env=e)
    if p.returncode:
        return "", "", (p.stdout + p.stderr).rstrip("\n")
    t = subprocess.run([str(XETAL), "type", "--ascii", "-e", prog], capture_output=True, text=True, env=e)
    if t.returncode:
        return "", "", (t.stdout + t.stderr).rstrip("\n")
    lines = t.stdout.rstrip("\n").splitlines()
    return p.stdout.rstrip("\n"), lines[-1] if lines else "", ""


def out_of_order(axis, names):
    return [f"{axis}: {a!r} comes before {b!r}; keep it alphabetical (case aside)"
            for a, b in zip(names, names[1:]) if a.casefold() > b.casefold()]


def rules(d):
    """Problems with the catalog's shape and fields, nothing run."""
    problems = [f"no entry {e!r}" for e in ENTRIES if e not in d]
    if problems:
        return problems
    idioms, langs = d["idioms"], d["languages"]
    for axis, names in (("idioms", "idiomNames"), ("languages", "languageNames")):
        if len(d[names]) != len(d[axis]):
            problems.append(f"{names}: {len(d[names])} names for {len(d[axis])} {axis}")
        if len(set(d[axis])) != len(d[axis]):
            problems.append(f"{axis}: a key repeats")
        problems += out_of_order(names, d[names])
    for i, name in zip(idioms, d["idiomNames"]):
        f = d["entry"].get(i)
        if f is None:
            problems.append(f"entry.{i}: missing")
            continue
        if f.get("name") != name:
            problems.append(f"entry.{i}.name: {f.get('name')!r}, but idiomNames says {name!r}")
        problems += [f"entry.{i}.{k}: not a field ({', '.join(FIELDS)})" for k in f if k not in FIELDS]
        problems += [f"entry.{i}.{k}: missing" for k in REQUIRED if not f.get(k)]
        if f.get("kind") not in KINDS:
            problems.append(f"entry.{i}.kind: {f.get('kind')!r}, not one of {KINDS}")
        st = f.get("status")
        if st not in STATUSES:
            problems.append(f"entry.{i}.status: {st!r}, not one of {STATUSES}")
        need = {"verified": ("xetal", "output", "type"), "shown": ("xetal", "reason"),
                "not-applicable": ("reason",)}.get(st, ())
        problems += [f"entry.{i}.{k}: a {st} idiom needs it" for k in need if not f.get(k)]
        if st == "verified" and f.get("reason"):
            problems.append(f"entry.{i}.reason: a verified idiom has no reason")
        for k in ("input", "xetal"):
            if not f.get(k, "").isascii():
                problems.append(f"entry.{i}.{k}: X_eTaL source is ASCII")
    problems += [f"entry.{i}: not an idiom" for i in d["entry"] if i not in idioms]
    for i, row in d["counterparts"].items():
        if i not in idioms:
            problems.append(f"counterparts.{i}: not an idiom")
        problems += [f"counterparts.{i}.{lang}: not a language" for lang in row if lang not in langs]
    return problems


def canonical():
    """Problems if X_eTaL's canonical writer would write the file differently."""
    with tempfile.TemporaryDirectory() as tmp:
        copy = Path(tmp) / "idioms.xtln"
        shutil.copy(CATALOG, copy)
        prog = '"d:" d_ata< "idioms.xtln"\n' + "".join(
            f'"idioms.xtln" []X_PUT ("{e}", d:{e})\n' for e in ENTRIES)
        (Path(tmp) / "rewrite.xtl").write_text(prog)
        p = subprocess.run([str(XETAL), "run", "rewrite.xtl"], cwd=tmp, capture_output=True, text=True, env=env())
        if p.returncode:
            return [f"canonical: rewriting failed:\n{p.stdout}{p.stderr}"]
        if copy.read_text() != CATALOG.read_text():
            return ["canonical: X_eTaL's writer lays the file out differently; "
                    "rewrite it with []X_PUT (docs/catalog.md)"]
    return []


def check():
    d = load()
    problems = rules(d)
    ran = 0
    for i in d["idioms"]:
        f = d["entry"].get(i, {})
        if f.get("status") != "verified":
            continue
        out, typ, err = run(f)
        ran += 1
        if err:
            problems.append(f"entry.{i}: does not run: {program(f)}\n{err}")
            continue
        if out != f.get("output"):
            problems.append(f"entry.{i}.output: {f.get('output')!r}, but it prints {out!r}")
        if typ != f.get("type"):
            problems.append(f"entry.{i}.type: {f.get('type')!r}, but its type is {typ!r}")
    problems += canonical()
    for p in problems:
        print(f"FAIL: {p}")
    counts = {s: sum(1 for f in d["entry"].values() if f.get("status") == s) for s in STATUSES}
    summary = ", ".join(f"{n} {s}" for s, n in counts.items())
    if problems:
        print(f"catalog: {len(problems)} problem(s)", file=sys.stderr)
        sys.exit(1)
    print(f"catalog: ok ({len(d['idioms'])} idioms: {summary}; {ran} run, outputs and types agree; canonical)")


def run_one(i):
    d = load()
    f = d["entry"].get(i)
    if f is None:
        sys.exit(f"catalog: no idiom {i!r}")
    out, typ, err = run(f)
    print(f"idiom: {i}")
    print(f"program: {program(f)}")
    if err:
        print(err)
        sys.exit(1)
    print("output:")
    print(out)
    print(f"type: {typ}")


def self_test():
    good = {"idioms": ["a", "b"], "idiomNames": ["A", "b"], "languages": ["k"], "languageNames": ["K"],
            "entry": {"a": dict(name="A", kind="xtl", category="c", tags="t", summary="s", source="x",
                                status="verified", xetal="1", output="1", type="Int"),
                      "b": dict(name="b", kind="xtl", category="c", tags="t", summary="s", source="x",
                                status="not-applicable", reason="r")},
            "counterparts": {"a": {"k": "1"}}}
    assert rules(good) == [], rules(good)
    bad = json.loads(json.dumps(good))
    bad["idiomNames"] = ["b", "A"]
    bad["entry"]["b"]["status"] = "maybe"
    bad["entry"]["a"]["xetal"] = "⍴ 1"
    bad["counterparts"]["a"]["zz"] = "?"
    found = rules(bad)
    for want in ("alphabetical", "status", "ASCII", "not a language", "idiomNames says"):
        assert any(want in p for p in found), (want, found)
    assert program({"input": "v := 1", "xetal": "v"}) == "v := 1; v"
    assert program({"xetal": "v"}) == "v"
    print("catalog: self-test ok")


def main(args):
    if args[:1] == ["--self-test"]:
        return self_test()
    if args[:1] == ["check"]:
        return check()
    if args[:1] == ["run"] and len(args) == 2:
        return run_one(args[1])
    if args[:1] == ["ids"]:
        d = load()
        return print("\n".join(i for i in d["idioms"] if d["entry"].get(i, {}).get("status") == "verified"))
    sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])
