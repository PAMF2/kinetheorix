# Kaggle Benchmark Fund — submission brief

Ready-to-paste companion for the application form. File under the
**Partnerships track** (individual/company builder working with DeepMind
engineers) or **Sponsorship track** (if filing through a university or
non-profit).

- Sponsorship form: https://services.google.com/fb/forms/kagglebenchmarksponsorship/
- Partnerships form: https://services.google.com/fb/forms/kagglebenchmarkpartnership/
- Fund announcement: https://www.kaggle.com/blog/5m-kaggle-benchmark-fund/
- Request for benchmarks: https://www.kaggle.com/blog/rfb-a-request-for-benchmarks/
- Build docs: https://www.kaggle.com/benchmarks/build

## Summary (paste into the form)

Kinetheorix is a physics modelling language with SI dimensional analysis,
an RK4 numerical solver, and Lean 4 + Mathlib proof checking. We propose
"The Lean for Physical Engineering and Science": 30 benchmark tasks where
a model must write physics that compiles dimensionally, simulates
correctly, and proves in Lean. Three independent verifiers (dimensions +
solver + proof) kill reward hacking and grading bugs by construction.
Priority-area fit: physical engineering (simulation checked by solvers),
science (mechanics, thermo, circuits, optics, fluids, quantum), plus agent
behaviour (false-premise refusal controls).

## Package contents (this repo)

- `docs/kaggle-fund-proposal.md` — full proposal: vision, four task
  families (model, prove, measure, break), Harbor mapping, 2026–2027 scale plan.
- `benchmarks/kaggle-tasks/` — 30 tasks, each with `instruction.md`,
  generated `tests.sh`, and `task.json`; shared `run.sh`
  (`sh run.sh <slug> <solution.phy>`, exit 0 = pass) and
  `environment/Dockerfile` (Rust 1.88 + Elan + warm Mathlib build).
- `tools/make_kaggle_tasks.py` — regenerates every card from one source
  of truth (`python tools/make_kaggle_tasks.py`).
- `tools/check_kaggle_oracles.py` — sweeps all 30 oracles
  (`python tools/check_kaggle_oracles.py`).
- `data/fall_public.csv`, `data/pendulum_public.csv` — public measurement samples.

## Verification evidence (all observed on this machine)

- `python tools/check_kaggle_oracles.py` → **30/30 task oracles green**
  (27 pass-tasks succeed; 3 break-tasks fail exactly as specified).
- `cargo test --locked` → 50 passed, 0 failed.
- `lake build PhysicsLib` → 1970 jobs, axioms limited to
  `propext, Classical.choice, Quot.sound`; `prove` rejects
  `wrong_energy.phy`, `false_step.phy`, `broken_rotation.phy` with diagnostics.
- Empty file (noop) fails every family: `experiment` → "expected input
  columns", `prove` → "missing prove statement".

## To file (owner checklist)

1. `git add` the new paths (`benchmarks/kaggle-tasks`,
   `data/fall_public.csv`, `data/pendulum_public.csv`,
   `docs/kaggle-fund-proposal.md`, `tools/make_kaggle_tasks.py`,
   `tools/check_kaggle_oracles.py`); leave `tools/__pycache__/` out.
2. Push a branch, open a PR, paste the Summary above into the fund form
   with the repo + PR link.
3. On acceptance: expand to parametric variants + private holdout rows
   (generators already support it via `hidden` fields).
