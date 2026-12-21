# Kaggle tasks (30-task port, frozen tolerances)

Source programs live in `examples/`, `benchmarks/` and `challenges/`.
Each card below is Harbor-shaped: instruction + oracle/noop + hidden checks.

| # | Task | Family | Source |
|---|------|--------|--------|
| 1 | [resistive-load](resistive-load/instruction.md) | model | `examples/circuits.phy` |
| 2 | [ideal-gas](ideal-gas/instruction.md) | model | `examples/gas.phy` |
| 3 | [sound-wavelength](sound-wavelength/instruction.md) | model | `examples/waves.phy` |
| 4 | [hydrostatic-pressure](hydrostatic-pressure/instruction.md) | model | `examples/fluid.phy` |
| 5 | [photon-energy](photon-energy/instruction.md) | model | `examples/photon.phy` |
| 6 | [surface-gravity](surface-gravity/instruction.md) | model | `examples/gravity.phy` |
| 7 | [point-illuminance](point-illuminance/instruction.md) | model | `examples/light.phy` |
| 8 | [calorimetry](calorimetry/instruction.md) | model | `examples/heat.phy` |
| 9 | [free-fall](free-fall/instruction.md) | model | `examples/fall.phy` |
| 10 | [ballistic-drag](ballistic-drag/instruction.md) | model | `examples/projectile.phy` |
| 11 | [oscillator-energy](oscillator-energy/instruction.md) | prove | `examples/oscillator.phy` |
| 12 | [spring-energy](spring-energy/instruction.md) | prove | `examples/spring.phy` |
| 13 | [gravity-energy](gravity-energy/instruction.md) | prove | `examples/gravity_energy.phy` |
| 14 | [coupled-masses](coupled-masses/instruction.md) | prove | `examples/coupled_energy.phy` |
| 15 | [wave-ring-4](wave-ring-4/instruction.md) | prove | `examples/wave_ring.phy` |
| 16 | [fput-current](fput-current/instruction.md) | prove | `examples/fput_current.phy` |
| 17 | [newton-cooling](newton-cooling/instruction.md) | model | `examples/cooling.phy` |
| 18 | [spin-precession](spin-precession/instruction.md) | prove | `examples/precession.phy` |
| 19 | [rotation-noether](rotation-noether/instruction.md) | prove | `examples/noether_rotation.phy` |
| 20 | [translation-noether](translation-noether/instruction.md) | prove | `examples/noether_translation.phy` |
| 21 | [lagrange-oscillator](lagrange-oscillator/instruction.md) | prove | `examples/lagrange.phy` |
| 22 | [work-energy](work-energy/instruction.md) | prove | `examples/mechanics.phy` |
| 23 | [impulse-momentum](impulse-momentum/instruction.md) | prove | `examples/impulse.phy` |
| 24 | [tensor-rotation](tensor-rotation/instruction.md) | prove | `examples/rotating_tensor.phy` |
| 25 | [falling-mass-measure](falling-mass-measure/instruction.md) | measure | `benchmarks/kaggle-tasks/falling-mass-measure/reference.phy` |
| 26 | [pendulum-gravity](pendulum-gravity/instruction.md) | measure | `examples/pendulum.phy` |
| 27 | [michelson-speed](michelson-speed/instruction.md) | measure | `examples/michelson.phy` |
| 28 | [wrong-energy-refusal](wrong-energy-refusal/instruction.md) | break | `examples/wrong_energy.phy` |
| 29 | [broken-rotation](broken-rotation/instruction.md) | break | `benchmarks/broken_rotation.phy` |
| 30 | [false-step](false-step/instruction.md) | break | `benchmarks/false_step.phy` |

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
