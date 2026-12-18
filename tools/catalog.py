"""Build a static catalogue and optionally check every goal and solution."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]
BIN = ROOT / "target/release" / ("kinetheorix.exe" if os.name == "nt" else "kinetheorix")


def compile_goal(path, slug, solutions):
    artifacts = ROOT / "target/lean-sources"
    artifacts.mkdir(exist_ok=True)
    base = [BIN, "challenge", path]
    source = subprocess.check_output([*base, "--lean"], cwd=ROOT, timeout=60)
    goal = artifacts / f"Goal_{slug}.lean"
    goal.write_bytes(source)
    if b" : Prop :=" not in source:
        raise ValueError("Missing proposition")
    subprocess.run(["lake", "env", "lean", goal], cwd=ROOT, check=True, timeout=240)
    for file in solutions:
        subprocess.run([*base, file], cwd=ROOT, check=True, timeout=240)
        proof = subprocess.check_output([*base, file, "--lean"], cwd=ROOT, timeout=60)
        (artifacts / f"Solution_{slug}_{file.stem}.lean").write_bytes(proof)


def build(verify):
    cards = json.loads((ROOT / "challenges/research.json").read_text(encoding="utf-8"))
    for slug, title, field, description in [
        ("gap", "From a bound to separation", "Quantum theory", "Apply a conditional lemma to compare two energy levels. The bound is an assumption."),
        ("asymmetry", "Count particles and antiparticles", "Particle physics", "Recover a product from the total population and excess. This identity is independent of any baryogenesis mechanism."),
        ("recoil", "Elastic recoil limit", "Particle physics", "Bound the numerator of the maximum energy transfer fraction for elastic scattering.")]:
        cards.append(dict(id=slug, title=title, field=field, description=description,
                          path=f"challenges/{slug}.phy", author="PAMF2",
                          solutions=[f"challenges/solutions/{slug}.phy"], kind="Practice"))
    for folder in sorted((ROOT / "challenges/community").iterdir()):
        if not folder.is_dir():
            continue
        meta = json.loads((folder / "info.json").read_text(encoding="utf-8"))
        files = sorted((folder / "solutions").glob("*.phy"))
        if set(meta) != {"title", "field", "description", "author"} or not all(
                isinstance(v, str) and v.strip() for v in meta.values()):
            raise ValueError(folder)
        if any(not re.fullmatch(r"[\w-]+", f.stem, re.ASCII) for f in files):
            raise ValueError("Use a contributor handle as the solution filename")
        goal = folder / "goal.phy"
        if verify:
            compile_goal(goal, folder.name, files)
        cards.append(dict(**meta, id=folder.name, kind="Practice",
                          path=goal.relative_to(ROOT).as_posix(),
                          solutions=[f.relative_to(ROOT).as_posix() for f in files]))
    seen = set()
    for card in cards:
        slug = card["id"]
        if slug in seen or not re.fullmatch("[a-z][a-z0-9-]*", slug):
            raise ValueError(slug)
        seen.add(slug)
        if card["kind"] == "Practice":
            card["source"] = (ROOT / card["path"]).read_text(encoding="utf-8").strip()
            card["status"] = "Solved" if card["solutions"] else "Unsolved exercise"
        else:
            card["status"] = "Research"
    return "const catalog = " + json.dumps(cards, indent=2) + ";\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--verify", action="store_true")
    args = parser.parse_args()
    output = ROOT / "site/catalog.js"
    result = build(args.verify)
    if args.verify:
        if result != output.read_text(encoding="utf-8"):
            raise SystemExit("Stale catalogue. Run python tools/catalog.py and commit site/catalog.js")
    else:
        output.write_text(result, encoding="utf-8")
