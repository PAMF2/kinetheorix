<div align="center">

# Kinetheorix

**Write physics equations. Check their dimensions. Prove identities with Lean 4.**

[![CI](https://github.com/PAMF2/kinetheorix/actions/workflows/ci.yml/badge.svg)](https://github.com/PAMF2/kinetheorix/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-2024-b45309)
[![MIT](https://img.shields.io/badge/license-MIT-087f73)](LICENSE)

[Quick start](#try-it) · [Lean proofs](#symbolic-proofs-with-lean-4) · [Examples](#physics-examples) · [Language](#language-v01) · [Roadmap](#research-roadmap)

</div>

**Can a compiler catch a missing factor of two in kinetic energy?** Units alone can't. Kinetheorix checks SI dimensions in Rust and translates symbolic claims into Lean 4 theorems. You can inspect the theorem before asking Lean to prove it.

[Try the work-energy proof](examples/work.phy) | [Inspect the impulse assumptions](examples/impulse.phy) | [See a claim that fails](examples/false.phy)

For numerical calculations, the compiler emits standalone Rust with no third-party dependencies.

```text
let voltage = 12 * V
let resistance = 3 * ohm
let current = voltage / resistance
let power = voltage * current
print power
```

**Output**  `power = 48 kg m^2 s^-3` (48 watts)

Change `voltage * current` to `voltage + current` and the compiler rejects the program before it generates code.

## Physics examples

Each link opens a complete program. The [integration tests](tests/cli.rs) compile and run the examples and check both the numerical results and the dimensions.

| Field | Program | Expected result |
| :--- | :--- | ---: |
| Mechanics | [Free fall](examples/fall.phy) | 29.43 m/s |
| DC circuits | [Resistive load](examples/circuits.phy) | 48 W |
| Thermodynamics | [Ideal gas pressure](examples/gas.phy) | 249,420 Pa |
| Acoustics | [Wavelength in air](examples/waves.phy) | 0.686 m |
| Fluid mechanics | [Gauge pressure](examples/fluid.phy) | 98,100 Pa |
| Quantum physics | [Photon energy](examples/photon.phy) | 3.313 × 10⁻¹⁹ J |
| Astrophysics | [Surface gravity](examples/gravity.phy) | 9.82 m/s² |
| Photometry | [On-axis illuminance](examples/light.phy) | 25 lx |
| Calorimetry | [Sensible heat](examples/heat.phy) | 41,840 J |

## Symbolic proofs with Lean 4

The numerical compiler can tell us that work and energy have the same dimensions. Can we also check the factor of two in the work-energy relation?

Assume one-dimensional motion from rest under constant acceleration. Take the kinematic equations and Newton's second law as definitions. Write twice the displacement as `a * t * t` so that no division is necessary.

```text
symbol mass = kg
symbol acceleration = m / s / s
symbol time = s
let speed = acceleration * time
let force = mass * acceleration
let twiceDistance = acceleration * time * time
prove force * twiceDistance == mass * speed * speed
```

Install [Elan](https://github.com/leanprover/elan) and run from the repository root. The toolchain file selects Lean 4.24.0. No Mathlib download is needed.

```sh
cargo run -- lean examples/work.phy    # inspect the generated theorem
cargo run -- prove examples/work.phy   # ask Lean to check it
cargo run -- prove examples/false.phy  # expected to exit with an error
```

The compiler checks dimensions, translates magnitudes to universally quantified Lean integers and invokes `grind`. Lean checks the generated theorem. The translation and dimensional checker are trusted Rust code. A failed tactic leaves the claim unverified.

### From assumptions to impulse

For constant mass and constant net force in one dimension, [impulse.phy](examples/impulse.phy) declares six quantities and ends with these lines.

```text
assume force == mass * acceleration
assume final == initial + acceleration * duration
prove force * duration == mass * final - mass * initial
```

Run `cargo run -- prove examples/impulse.phy`. Each assumption becomes a premise of the generated theorem. Remove the second assumption and the velocity change is unconstrained. Lean can no longer establish the conclusion. Inconsistent premises can make any conclusion provable, so inspect the model as well as the proof.

The proof fragment admits `symbol` declarations with unit products or quotients, immutable `let` bindings, optional equality assumptions and one final `prove lhs == rhs`. Expressions support nonnegative integer literals up to u64, addition, subtraction and multiplication. This proves a polynomial identity over integers under the stated definitions. It does not verify floating-point execution, derive the kinematic equations or establish that a model describes nature.

## What can a compiler catch?

Consider a 2 kg object falling from rest for three seconds. Assume constant gravity and ignore air resistance. Here is the entire [program](examples/fall.phy).

```text
let mass = 2 * kg
let gravity = 9.81 * m / s / s
let time = 3 * s
let speed = gravity * time
let force = mass * gravity
let energy = mass * speed * speed / 2
print speed
print force
print energy
```

The compiled program prints

```text
speed = 29.43 m s^-1
force = 19.62 kg m s^-2
energy = 866.1249 kg m^2 s^-2
```

Now try [adding a distance to a duration](examples/invalid.phy).

```text
let distance = 10 * m
let duration = 2 * s
let impossible = distance + duration
```

The compiler exits before emitting any Rust.

```text
line 3: incompatible dimensions m and s
```

There is a more interesting mistake the dimensional checker **cannot** catch. Delete the division by two from the kinetic energy equation. The answer doubles, and the dimensions still check out. Establishing the correct factor requires reasoning from the physical model. That gap motivates the longer-term work on formal proofs.

## Try it

Install [Rust](https://rustup.rs/) 1.85 or newer. Clone the repository and run the tests, including a native compilation of the example.

```sh
git clone https://github.com/PAMF2/kinetheorix.git
cd kinetheorix
cargo test --locked
cargo build --release --locked
cargo run -- check examples/fall.phy
```

Generate and run a native executable in Bash.

```sh
cargo run -- emit examples/fall.phy > target/fall.rs
rustc target/fall.rs -o target/fall
./target/fall
```

Or use Windows PowerShell.

```powershell
cargo run -- emit examples/fall.phy | Set-Content -Encoding ascii target/fall.rs
rustc target/fall.rs -o target/fall.exe
.\target\fall.exe
```

## Language v0.1

```text
let distance = 10 * m
let duration = 2 * s
let speed = distance / duration
print speed
```

One statement per line. Separate tokens with spaces. Start comments with #. Names begin with an ASCII letter and continue with letters, digits or underscores. Bindings are immutable. Unit names are case-sensitive.

| Group | Symbols |
| --- | --- |
| SI base | `kg m s A K mol cd` |
| Mechanics and frequency | `N Pa J W Hz` |
| Electricity and magnetism | `C V ohm T F` |

Multiplication and division precede addition and subtraction, with left associativity. Use intermediate names for grouping.

Parentheses, unit conversions and vectors are outside v0.1.

## How it works

The compiler tracks integer exponents in the order [kg, m, s, A, K, mol, cd]. Products add exponents and quotients subtract them. Addition and subtraction require identical dimensions. Try `let bad = m + s` to see a line-numbered error. Calculations use f64 and generated programs reject non-finite bindings at runtime.

## Research roadmap

- Introduce a typed expression tree shared by all backends.
- Extend the Lean backend to rational and real quantities and support inequalities.
- Add time evolution and test integrators against analytic solutions.
- Track observations and uncertainties separately from predictions. Evaluate agent-proposed hypotheses on held-out data.

Only dimensional checking and numerical code generation are implemented. Matching dimensions alone cannot establish a physical law.

## License

[MIT](LICENSE).
