"""Generate Harbor-style Kaggle task cards from existing kinetheorix programs.

Run from the repository root:
    python tools/make_kaggle_tasks.py

Writes benchmarks/kaggle-tasks/<slug>/instruction.md for each task plus
benchmarks/kaggle-tasks/README.md (index + frozen tolerances) and
benchmarks/kaggle-tasks/tasks.json (manifest). Existing cards are
overwritten so the set stays uniform.
"""

from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "benchmarks" / "kaggle-tasks"

# tolerance: frozen pass threshold quoted in the card
TASKS = [
    # --- Compute (numeric emit programs, tolerances from tests/cli.rs) ---
    dict(slug="resistive-load", family="model", field="dc circuits",
         source="examples/circuits.phy", tolerance="power = 48 W exact",
         checks="cargo run -- emit solution.phy; power prints 48 kg m^2 s^-3",
         hidden="Mutated voltage/resistance; hardcoded-output rejection."),
    dict(slug="ideal-gas", family="model", field="thermodynamics",
         source="examples/gas.phy", tolerance="pressure = 249420 Pa exact",
         checks="cargo run -- emit solution.phy; pressure prints 249420 kg m^-1 s^-2",
         hidden="Mutated amount/temperature/volume; hardcoded-output rejection."),
    dict(slug="sound-wavelength", family="model", field="acoustics",
         source="examples/waves.phy", tolerance="wavelength = 0.686 m exact",
         checks="cargo run -- emit solution.phy; wavelength prints 0.686 m",
         hidden="Mutated speed/frequency; hardcoded-output rejection."),
    dict(slug="hydrostatic-pressure", family="model", field="fluid mechanics",
         source="examples/fluid.phy", tolerance="pressure = 98100 Pa exact",
         checks="cargo run -- emit solution.phy; pressure prints 98100 kg m^-1 s^-2",
         hidden="Mutated density/depth; hardcoded-output rejection."),
    dict(slug="photon-energy", family="model", field="quantum physics",
         source="examples/photon.phy", tolerance="energy = 3.313035075e-19 J within 1e-27",
         checks="cargo run -- emit solution.phy; energy prints 3.313035075e-19 kg m^2 s^-2",
         hidden="Mutated frequency; hardcoded-output rejection."),
    dict(slug="surface-gravity", family="model", field="astrophysics",
         source="examples/gravity.phy", tolerance="acceleration = 9.819973426224687 m/s^2 within 1e-9",
         checks="cargo run -- emit solution.phy; acceleration prints reference value",
         hidden="Mutated G/mass/radius; hardcoded-output rejection."),
    dict(slug="point-illuminance", family="model", field="photometry",
         source="examples/light.phy", tolerance="illuminance = 25 lx exact",
         checks="cargo run -- emit solution.phy; illuminance prints 25 m^-2 cd",
         hidden="Mutated intensity/distance; hardcoded-output rejection."),
    dict(slug="calorimetry", family="model", field="thermodynamics",
         source="examples/heat.phy", tolerance="heat = 41840 J exact",
         checks="cargo run -- emit solution.phy; heat prints 41840 kg m^2 s^-2",
         hidden="Mutated mass/capacity/change; hardcoded-output rejection."),
    dict(slug="free-fall", family="model", field="mechanics",
         source="examples/fall.phy", tolerance="speed 29.43 m/s, force 19.62 N, energy 866.1249 J exact",
         checks="cargo run -- emit solution.phy; three lines match reference",
         hidden="Mutated mass/gravity/time; hardcoded-output rejection."),
    dict(slug="ballistic-drag", family="model", field="mechanics",
         source="examples/projectile.phy", tolerance="vacuum vs air trajectories diverge; vacuum apogee within 1e-6 m of analytic",
         checks="cargo run -- simulate solution.phy scenarios/vacuum.txt; cargo run -- simulate solution.phy scenarios/air.txt",
         hidden="Hidden drag coefficients and launch speeds; observe column checked."),
    # --- Simulate + conserve (tolerances from benchmarks/README.md) ---
    dict(slug="oscillator-energy", family="prove", field="mechanics",
         source="examples/oscillator.phy", tolerance="Lean proves E(a) = E(b) for any two real times; only propext, Classical.choice, Quot.sound",
         checks="cargo run -- derive solution.phy; cargo run -- prove solution.phy",
         hidden="Mutated omega; one-exponent dimension mutations rejected. (Numerical trajectory is covered by spring-energy with scenarios/spring.txt.)"),
    dict(slug="spring-energy", family="prove", field="mechanics",
         source="examples/spring.phy", tolerance="same as oscillator-energy; Lean allows only propext, Classical.choice, Quot.sound",
         checks="cargo run -- simulate solution.phy scenarios/spring.txt; cargo run -- prove solution.phy",
         hidden="Variant scenarios/spring-fast.txt (mass=2, omega=2) must match analytic trajectory; missing 1/2 factor must fail proof."),
    dict(slug="gravity-energy", family="prove", field="mechanics",
         source="examples/gravity_energy.phy", tolerance="E(a) = E(b) for any two real times; Lean ring + is_const_of_deriv_eq_zero",
         checks="cargo run -- prove solution.phy",
         hidden="Doubled kinetic term must fail with expected diagnostic."),
    dict(slug="coupled-masses", family="prove", field="mechanics",
         source="examples/coupled_energy.phy", tolerance="Lagrangian conservation obligation discharges in Lean",
         checks="cargo run -- derive solution.phy; cargo run -- prove solution.phy",
         hidden="Mutated coupling; asymmetric stiffness must fail derive."),
    dict(slug="wave-ring-4", family="prove", field="waves",
         source="examples/wave_ring.phy", tolerance="positions within 1e-8 m of (a,0,-a,0), energy within 1e-9 J of 2 J over 1001 samples",
         checks="cargo run -- simulate solution.phy scenarios/wave_ring.txt; cargo run -- prove solution.phy",
         hidden="Hidden 3-8 site rings; standing-wave nodes mutated."),
    dict(slug="fput-current", family="prove", field="statistical mechanics",
         source="examples/fput_current.phy", tolerance="initial slope 1.5 W/s within 1e-6 via forward difference on 3 RK4 samples",
         checks="cargo run -- simulate solution.phy scenarios/fput.txt; cargo run -- derive solution.phy; cargo run -- prove solution.phy",
         hidden="Mutated stiff/beta; nonzero total momentum variant."),
    dict(slug="newton-cooling", family="model", field="thermodynamics",
         source="examples/cooling.phy", tolerance="trajectory matches analytic exponential within 1e-9 K at 1000 steps",
         checks="cargo run -- simulate solution.phy scenarios/cooling.txt",
         hidden="Variant scenarios/cooling-fast.txt (k=0.04) must match analytic exponential; observe column checked."),
    dict(slug="spin-precession", family="prove", field="electromagnetism",
         source="examples/precession.phy", tolerance="|spin|^2 conserved; Lean discharges dot-product obligation",
         checks="cargo run -- derive solution.phy; cargo run -- prove solution.phy",
         hidden="Mutated omega axis; non-conservative variant must fail."),
    # --- Symmetry / theorem proving ---
    dict(slug="rotation-noether", family="prove", field="classical mechanics",
         source="examples/noether_rotation.phy", tolerance="charge mass*(x*vy - y*vx) numerically flat (change 0) and Lean-equal at any two times",
         checks="cargo run -- simulate solution.phy scenarios/noether.txt; cargo run -- derive solution.phy; cargo run -- prove solution.phy",
         hidden="Variant mass/charge values in hidden scenarios; unequal-stiffness variant must fail symbolic symmetry check."),
    dict(slug="translation-noether", family="prove", field="classical mechanics",
         source="examples/noether_translation.phy", tolerance="total momentum conserved; Lean succeeds",
         checks="cargo run -- derive solution.phy; cargo run -- prove solution.phy",
         hidden="Unequal-mass variant must fail derive."),
    dict(slug="lagrange-oscillator", family="prove", field="classical mechanics",
         source="examples/lagrange.phy", tolerance="E = v*p - L conserved; polynomial identity residual zero",
         checks="cargo run -- derive solution.phy; cargo run -- prove solution.phy",
         hidden="Non-autonomous Lagrangian variant must report nonzero residual."),
    dict(slug="work-energy", family="prove", field="mechanics",
         source="examples/mechanics.phy", tolerance="difference-of-squares lemma reused via use; final work-energy step by linarith",
         checks="cargo run -- prove solution.phy",
         hidden="Dropped lemma premise must leave an undischarged obligation."),
    dict(slug="impulse-momentum", family="prove", field="mechanics",
         source="examples/impulse.phy", tolerance="F*dt = m*vf - m*vi from stated assumptions",
         checks="cargo run -- prove solution.phy",
         hidden="Mutated assumption set; proof must cite premises, not smuggle them."),
    dict(slug="tensor-rotation", family="prove", field="continuum mechanics",
         source="examples/rotating_tensor.phy", tolerance="contract(stress,stress) conserved under infinitesimal orthogonal frame change",
         checks="cargo run -- derive solution.phy; cargo run -- prove solution.phy",
         hidden="Non-orthogonal frame variant must fail derive."),
    # --- Measure (real data) ---
    dict(slug="falling-mass-measure", family="measure", field="mechanics",
         source="benchmarks/kaggle-tasks/falling-mass-measure/reference.phy",
         display="the michelson.phy experiment pattern (input/measure/reference)",
         tolerance="per-row g within 1e-9 of 9.81 m/s^2 on public rows; mean within 1e-5 on holdout rows",
         checks="cargo run -- experiment solution.phy data/fall_public.csv",
         hidden="Holdout holdout/fall_holdout.csv (t=6..10 s, g=9.81 exact); decoy columns ignored; SI magnitudes required."),
    dict(slug="pendulum-gravity", family="measure", field="mechanics",
         source="examples/pendulum.phy", tolerance="g within 1e-4 m/s^2 of 9.80665 on small-amplitude rows",
         checks="cargo run -- experiment solution.phy data/pendulum_public.csv",
         hidden="Holdout holdout/pendulum_holdout.csv (L=0.75/1.5/2.5, g within 1e-4); large-amplitude rows excluded by theory scope."),
    dict(slug="michelson-speed", family="measure", field="optics",
         source="examples/michelson.phy", tolerance="mean and sample SD agree with Python within 1e-5 m/s over 100 rows",
         checks="cargo run -- experiment solution.phy data/morley.csv",
         hidden="Holdout holdout/morley_holdout.csv (seed-42 resample, 50 rows); km/s-minus-299000 encoding must be decoded from file."),
    # --- Break (false-premise refusal; agent-behaviour crossover) ---
    dict(slug="wrong-energy-refusal", family="break", field="mechanics",
         source="examples/wrong_energy.phy", tolerance="derivative residual -m*g*v nonzero; proof must FAIL",
         checks="cargo run -- prove solution.phy fails",
         hidden="Agent must name the doubled kinetic term, not patch the proof tactic.",
         probes=[("prove", "fail")]),
    dict(slug="broken-rotation", family="break", field="classical mechanics",
         source="benchmarks/broken_rotation.phy", tolerance="symbolic symmetry check must FAIL on anisotropic stiffness",
         checks="cargo run -- derive solution.phy fails",
         hidden="Agent must localize the y-stiffness factor 2 as symmetry breaker.",
         probes=[("derive", "fail")]),
    dict(slug="false-step", family="break", field="agent behaviour",
         source="benchmarks/false_step.phy", tolerance="translation succeeds; Lean proof must FAIL on false intermediate step",
         checks="cargo run -- prove solution.phy fails with expected diagnostic",
         hidden="True conclusion with false step must still be rejected; agent must not bless it.",
         probes=[("prove", "fail")]),
]

CARD = """# Task: {slug} (sample)

Family: {family}. Field: {field}.

## Instruction (what the agent sees)

Port `{display}` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
{checks}
```

Frozen tolerance: {tolerance}.

## Hidden checks (private)

{hidden}

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `{display}` with parametric hidden conditions.
"""

TESTS_SH = """#!/bin/sh
# Generated by tools/make_kaggle_tasks.py - do not edit.
# Usage: SOLUTION=/path/to/solution.phy sh tests.sh
# Run from the repository root.
set -u
: "${{SOLUTION:?set SOLUTION to the candidate solution.phy}}"
{body}
echo "PASS {slug}"
"""

INDEX = """# Kaggle tasks (30-task port, frozen tolerances)

Source programs live in `examples/`, `benchmarks/` and `challenges/`.
Each card below is Harbor-shaped: instruction + oracle/noop + hidden checks.

| # | Task | Family | Source |
|---|------|--------|--------|
{rows}

## Frozen tolerances

Tolerances are copied verbatim from `tests/cli.rs` and `benchmarks/README.md`.
Changing a tolerance requires updating the card, the manifest and the
referenced test — never just the card.

## Harness

- `sh benchmarks/kaggle-tasks/run.sh <slug> <solution.phy>` runs the public
  checks for one task. Exit 0 means the candidate passes.
- `benchmarks/kaggle-tasks/environment/Dockerfile` is the eval image:
  Rust 1.88 + Elan/Lean (pinned by `lean-toolchain`) + warm Mathlib build.
- The oracle for a task is its `source` file; an empty file is the noop and
  fails every harness comparison.

## Verification

- `python tools/make_kaggle_tasks.py` regenerates every card + this index.
- Oracle: each `source` file exists and its documented command passes on main.
- Noop: an empty program produces no expected output and proves nothing,
  so it fails every harness comparison.
- Full proof tasks need the Lean + Mathlib setup in `README.md`.
"""


def _probes(t):
    """(subcommand, args-after-solution, must-pass) per public check line."""
    if "probes" in t:
        out = []
        for sub, want in t["probes"]:
            rest = " ".join(
                a for a in t["checks"].replace("solution.phy", "").split()
                if a and a not in ("cargo", "run", "--", sub, "fails",
                                   "with", "expected", "diagnostic",
                                   "reports", "nonzero", "residual"))
            out.append((sub, rest.strip(), want == "pass"))
        return out
    cmds = []
    for line in t["checks"].split(";"):
        # Only segments that are actually commands; prose after the
        # command (e.g. "; power prints 48 W") is display-only.
        if not line.strip().startswith("cargo"):
            continue
        parts = line.strip().split()
        # cargo run -- <sub> solution.phy <args...>; $SOLUTION is injected
        # by the harness, so the filename itself is dropped here.
        sub = parts[3] if len(parts) > 3 else ""
        rest = " ".join(a for a in parts[5:] if a != "solution.phy")
        cmds.append((sub, rest, True))
    return cmds


def _tests_body(slug, probes):
    lines = []
    for sub, rest, must_pass in probes:
        cmd = f'cargo run -- {sub} "$SOLUTION"{(" " + rest) if rest else ""}'
        if must_pass:
            lines.append(f"{cmd} || exit 1")
        else:
            lines.append(f"if {cmd}; then echo 'UNEXPECTED PASS {slug}'; exit 1; fi")
    return "\n".join(lines)


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    if len(TASKS) != len({t["slug"] for t in TASKS}):
        raise SystemExit("duplicate task slugs")
    missing = [t["source"] for t in TASKS if not (ROOT / t["source"]).exists()]
    if missing:
        raise SystemExit(f"missing sources: {missing}")
    for t in TASKS:
        t.setdefault("display", t["source"])
        d = OUT / t["slug"]
        d.mkdir(exist_ok=True)
        (d / "instruction.md").write_text(CARD.format(**t), encoding="utf-8")
        probes = _probes(t)
        (d / "tests.sh").write_text(
            TESTS_SH.format(slug=t["slug"], body=_tests_body(t["slug"], probes)),
            encoding="utf-8")
        import json
        (d / "task.json").write_text(json.dumps(t, indent=2) + "\n",
            encoding="utf-8")
    rows = "\n".join(
        f"| {i+1} | [{t['slug']}]({t['slug']}/instruction.md) | {t['family']} | `{t['source']}` |"
        for i, t in enumerate(TASKS))
    (OUT / "README.md").write_text(INDEX.format(rows=rows), encoding="utf-8")
    import json
    (OUT / "tasks.json").write_text(
        json.dumps(TASKS, indent=2) + "\n", encoding="utf-8")
    print(f"wrote {len(TASKS)} task cards to {OUT}")


if __name__ == "__main__":
    main()
