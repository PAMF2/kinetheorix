# Installation

Build the compiler first. Add Lean when you are ready to verify a theorem.

## Prerequisites

| Tool | When you need it |
|---|---|
| [Git](https://git-scm.com/) | Clone the project and contribute changes |
| [Rust 1.88+](https://rustup.rs/) | Compile and run the language |
| [Elan](https://lean-lang.org/install/) | Install the pinned Lean toolchain and Lake for proofs |
| Python 3.10+ | Run benchmarks, generate experiments and use the proof loop |

## Build the compiler

Run these commands in a terminal. The rest of this documentation assumes your working directory is the repository root.

```sh
git clone https://github.com/PAMF2/kinetheorix.git
cd kinetheorix
cargo build --locked --release
cargo run -- check examples/fall.phy
```

The final line should print `dimensions OK`. The release executable lives in `target/release` and has an `.exe` extension on Windows. Running `cargo run --` builds and runs the local development binary.

## Set up Lean

Install Elan and reopen your terminal. Lake reads `lean-toolchain` in this repository. The first dependency download needs network access and can take several minutes.

```sh
lake --version
lake exe cache get Mathlib.Analysis.Calculus.ContDiff.Basic Mathlib.Analysis.Calculus.MeanValue Mathlib.Analysis.Calculus.Deriv.Mul Mathlib.Analysis.Calculus.Deriv.Pow Mathlib.Tactic.Ring Mathlib.Tactic.Linarith Mathlib.Tactic.Positivity Mathlib.Analysis.Normed.Field.Lemmas Mathlib.Tactic.FinCases Mathlib.Algebra.BigOperators.Fin Mathlib.Data.Fin.VecNotation
lake build PhysicsLib
```

## Verify the installation

```sh
cargo run -- prove examples/spring.phy
```

Look for `Verified by Lean 4`. If Lake cannot find a module, follow the [setup diagnostics](troubleshooting.html#missing-tools). You can already [simulate a trajectory](dynamics.html) with Rust alone.
