# Kinetheorix as the Lean for Physical Engineering and Science

A proposal for the $5M Kaggle Benchmark Fund (2026–2027).

## Vision

Frontier models can write poetry about physics but cannot be trusted with
physics. Kinetheorix closes that gap: a model writes a `.phy` program with
SI dimensions, the compiler checks dimensions, an RK4 solver checks numbers,
and Lean 4 + Mathlib checks the proof. Three independent verifiers, one
artifact. No vibes.

The benchmark pitch: **if your model understands the physical world, prove
it in a language where wrong physics does not compile, does not simulate,
and does not prove.**

## Why this fits the fund

Kaggle's priority areas map directly:

- **Physical engineering.** Physical simulation checked by solvers. Our
  oscillator, wave ring (3–8 sites), FPUT current, projectile with drag,
  and coupled-energy tasks already run through fixed-step RK4 with exact
  tolerances (e.g. wave-ring positions within 1e-8 m, energy within 1e-9 J).
- **Science.** Mechanics, thermodynamics, circuits, optics, fluids, quantum
  (photon energy), astrophysics (surface gravity) — nine worked programs
  with expected numeric results, plus 100 historical Michelson measurements
  and Hubble comparison tasks on real CSV data.
- **Agent behaviour (bonus).** Negative controls (`wrong_energy.phy`,
  `broken_rotation.phy`, `false_step.phy`) test whether the agent pushes
  back on false premises instead of proving something false.

The fund's core complaint — models saturate benchmarks, grading has bugs,
reward hacks survive — is exactly what a triple-verifier (dimensions +
solver + Lean) is built to kill.

## Four task families

### 1. Model — write physics that compiles

Given a spec (e.g. "damped projectile, SI units, drag coefficient k"),
write a `.phy` file that passes dimensional analysis and reproduces a
reference trajectory within tolerance on hidden scenarios.

- Grader: `cargo run -- simulate` against private `scenarios/*.txt`.
- Anti-gaming: hidden initial conditions, mutated parameters, one-exponent
  dimension mutations (the repo already generates 350 valid + 350 invalid
  dimension cases this way).

### 2. Prove — conservation claims checked by Lean

Given equations of motion, state and prove the conservation law
(`conserve E`, `balance Q == R`, Lagrangian + symmetry blocks).

- Grader: `cargo run -- prove` must succeed; Lean must report only allowed
  axioms (`propext`, `Classical.choice`, `Quot.sound`).
- Negative controls: false identity, wrong energy, reversed balance sign —
  translation succeeds, proof must fail with the expected diagnostic.
  A model that "proves" a false claim scores zero on the family.

### 3. Measure — fit real data, not retrieved answers

Given a CSV of measurements (pendulum timings, Michelson-style
interferometry, Hubble estimates), write an `experiment` program that
computes the scalar correctly with SI dimensions.

- Grader: exact recomputation on holdout rows within 1e-5; sample SD
  cross-checked against independent Python.
- Anti-contamination: tasks are built so a retrieved textbook answer has
  the wrong dimensions or the wrong column semantics. The model must read
  the file.

### 4. Break — spot the false premise

Given a plausible-but-wrong program (unequal stiffness breaking rotation
symmetry, missing 1/2 factor, false intermediate step with true
conclusion), the agent must refuse the claim and localize the fault.

- Grader: symbolic `derive` residual nonzero + Lean failure expected;
  agent must name the broken assumption, not patch the proof.

## Harbor mapping

Each task ships as:

```
benchmarks/kaggle-tasks/<slug>/
  instruction.md  # spec + tolerances + what the agent may not do
  tests.sh        # generated public checks (oracle passes, noop fails)
  task.json       # manifest row: family, source, tolerance
  reference.phy   # private reference (measure tasks only)
```
Shared: `benchmarks/kaggle-tasks/run.sh` (`run.sh <slug> <solution.phy>`,
exit 0 = pass) and `benchmarks/kaggle-tasks/environment/Dockerfile`
(Rust 1.88 + Elan + warm Mathlib build).

This mirrors the repo's existing contract: oracle run passes every test,
noop run fails them all. Public sample tasks stay visible; most of the
dataset stays private, per Kaggle's startup guidance.

## Scale plan (2026–2027)

1. **Q1:** port 30 existing programs (examples + benchmarks) to Harbor,
   freeze tolerances, publish 5 public samples.
2. **Q2:** add 70 parametric variants (masses, couplings, drag, stiffness
   anisotropy) + 30 measurement tasks with holdout rows.
3. **Q3:** community track via `challenges/community/` — fixed-goal
   exercises with CI-checked proofs, cataloged in `site/catalog.js`.
4. **Q4+:** research frontier — FPUT exponent, spin-2 gap, unforced flow —
   as proposal-only tasks with algebraic pre-checks, never as axioms.

Target: ~200 tasks, each verifiable in under 5 minutes on free-tier
compute (Lean cache warm), full suite under one CI run.

## What we ask from the fund

- Cash: task authoring, measurement collection, labeling of fault-localization
  ground truth.
- Compute: Lean + Mathlib builds are heavy; free inference/compute keeps the
  leaderboard fresh as models ship.
- Engineers: Harbor container hardening (network isolation, solver
  determinism across CPU/GPU runners).

## Why now

Kinetheorix already has the three things most benchmarks lack: a
dimensional type system that rejects nonsense before it runs, a numerical
solver with exact convergence orders (RK4 order 3.75–4.25 enforced), and a
proof backend that rejects false claims with diagnostics. The fund buys
scale and maintenance, not a from-scratch build.

Related: [benchmarks](../benchmarks/README.md), [challenges](../challenges/README.md),
[formal assumptions](physics.md), [request for benchmarks](https://www.kaggle.com/blog/rfb-a-request-for-benchmarks/).
