<div align="center">

# Kinetheorix

**Write physics equations. Check their dimensions. Prove identities with Lean 4.**

[![CI](https://github.com/PAMF2/kinetheorix/actions/workflows/ci.yml/badge.svg)](https://github.com/PAMF2/kinetheorix/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-2024-b45309)
[![MIT](https://img.shields.io/badge/license-MIT-087f73)](LICENSE)

[Quick start](#try-it) · [Lean proofs](#symbolic-proofs-with-lean-4) · [Examples](#physics-examples) · [Language](#language-v01) · [Roadmap](#research-roadmap)

</div>

**Can a compiler catch a missing factor of two in kinetic energy?** Units alone can't. Kinetheorix checks SI dimensions in Rust and translates symbolic claims into Lean 4 theorems. You can inspect the theorem before asking Lean to prove it.

[Prove energy conservation](#conservation-laws-over-the-reals) | [Try the work-energy proof](examples/work.phy) | [Inspect the impulse assumptions](examples/impulse.phy) | [See a claim that fails](examples/false.phy)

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

## Conservation laws over the reals

[Free fall](examples/gravity_energy.phy) gives a small example. Height increases upwards and the signed velocity decreases at a constant rate.

```text
symbol gravity = m / s / s
symbol mass = kg
state height = m
state speed = m / s
rate height = speed
rate speed = -1 * gravity
conserve mass * speed * speed / 2 + mass * gravity * height
```

For **any two real times** a and b, the generated theorem states that E(a) = E(b). Each state is an arbitrary function from real time to a real magnitude. Each rate becomes a hypothesis about its derivative at every time. Mass and gravity are constant parameters. No trajectory is sampled.

The compiler builds a derivative proof from Mathlib's sum, product and constant division rules. Lean normalizes the resulting expression to zero with `ring`, then applies `is_const_of_deriv_eq_zero`. Run the following from the repository root with Git, Rust and [Elan](https://github.com/leanprover/elan) on PATH. The first run downloads the pinned Mathlib dependencies.

```sh
lake exe cache get Mathlib.Analysis.Calculus.MeanValue Mathlib.Analysis.Calculus.Deriv.Mul Mathlib.Tactic.Ring
cargo run -- lean examples/gravity_energy.phy
cargo run -- prove examples/gravity_energy.phy
cargo run -- prove examples/oscillator.phy
cargo run -- prove examples/wrong_energy.phy  # expected failure
```

[Remove the factor of 1/2](examples/wrong_energy.phy) and the derivative becomes −mgv, which need not vanish. [The harmonic oscillator](examples/oscillator.phy) uses the same compiler to prove conservation of energy per unit mass.

The dynamics fragment accepts signed integer coefficients, addition, subtraction, multiplication and division by positive integer literals. Declare exactly one rate per state and finish with a single `conserve` expression. A proof is conditional on the differential equations. It establishes neither existence of solutions nor experimental validity. The Rust translator and dimensional checks remain trusted.


## Three more proofs to try

After the Mathlib setup above, run `cargo run -- prove examples/angular.phy` or substitute any file below. Use `lean` in place of `prove` to inspect the generated theorem.

| Model | Hypotheses | What Lean checks |
| --- | --- | --- |
| [Planar oscillator](examples/angular.phy) | Acceleration is −ω² times position | Specific angular momentum x vᵧ − y vₓ is constant |
| [Complex amplitude](examples/quantum.phy) | A single amplitude obeys i dψ/dt = ωψ for real constant ω | The squared modulus stays constant. Normalization at one instant is preserved |
| [Lorentz transformation](examples/boost.phy) | The two real coefficients satisfy ch² − sh² = 1 | The transformation preserves (ct)² − x² in 1+1 dimensions |

```text
symbol omega = Hz
vector2 psi = 1
rate psi = omega * psi.y , -1 * omega * psi.x
conserve dot psi psi
```

Here `psi.x` and `psi.y` represent the real and imaginary parts. The compiler expands a `vector2` into two real functions with matching dimensions. Give both rates on one line, with spaces around the comma. A final `conserve dot a b` uses the Euclidean dot product, while `conserve det a b` uses the signed 2D determinant. Both are scalar claims.

For algebraic proofs, put `real` on the first non-comment line to use Mathlib's real numbers. Without it, algebraic symbols range over integers. The `real` mode uses the same polynomial syntax. Neither mode proves the input assumptions.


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

Install [Elan](https://github.com/leanprover/elan) and run from the repository root. The toolchain file selects Lean 4.24.0. The integer examples below run without Mathlib.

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

The integer fragment admits `symbol` declarations with unit products or quotients, immutable `let` bindings, optional equality assumptions and one final `prove lhs == rhs`. Expressions support nonnegative integer literals up to u64, addition, subtraction and multiplication. This proves a polynomial identity over integers under the stated definitions. It does not verify floating-point execution, derive the kinematic equations or establish that a model describes nature.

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

There is a more interesting mistake the dimensional checker **cannot** catch. Delete the division by two from the kinetic energy equation. The answer doubles, and the dimensions still check out. Establishing the correct factor requires reasoning from the physical model. The real-valued conservation example above checks this factor using the equations of motion.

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

Numerical programs currently use scalars. The dynamics proof backend also supports planar vectors. Parentheses and automatic unit conversions are outside v0.1.

## How it works

The compiler tracks integer exponents in the order [kg, m, s, A, K, mol, cd]. Products add exponents and quotients subtract them. Addition and subtraction require identical dimensions. Try `let bad = m + s` to see a line-numbered error. Calculations use f64 and generated programs reject non-finite bindings at runtime.

## Research roadmap

- Introduce a typed expression tree shared by all backends.
- Support inequalities and conservation laws on bounded time intervals.
- Add time evolution and test integrators against analytic solutions.
- Track observations and uncertainties separately from predictions. Evaluate agent-proposed hypotheses on held-out data.

The numerical backend generates Rust. The symbolic and dynamics backends generate Lean proofs. Neither checks a model against observations.

## License

[MIT](LICENSE).
