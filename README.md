<div align="center">

# Kinetheorix

**Write physics equations. Check their dimensions. Prove identities with Lean 4.**

[![CI](https://github.com/PAMF2/kinetheorix/actions/workflows/ci.yml/badge.svg)](https://github.com/PAMF2/kinetheorix/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-2024-b45309)
[![MIT](https://img.shields.io/badge/license-MIT-087f73)](LICENSE)

</div>

**Kinetheorix** is an experimental language for physics. Write equations with SI units, simulate a system, analyze measurements and ask Lean 4 to verify a claim about the model.

[Challenges](challenges/README.md) | [Quick start](#try-it) · [Benchmarks](benchmarks/README.md) · [Offline lab](docs/lab.html) · [Proof examples](#build-a-proof-from-smaller-theorems)

## Can the energy current change in an isolated ring?

The [worked derivation](site/transport.md) gives an exact current derivative for four masses with nonlinear springs. The language now accepts `balance Q == R` for proofs that the time derivative of Q is R. The second file evaluates that rate at zero total momentum.

```sh
cargo run -- prove examples/fput_current.phy
cargo run -- prove examples/fput_witness.phy
```

Browse [installation](site/install.md), [quickstart](site/quickstart.md), [the CLI](site/reference.md), [example programs](site/examples.md) and [common errors](site/troubleshooting.md).

## Community proof lab

[Explore nine research questions](challenges/research.json), contribute a [fixed-goal exercise](challenges/README.md) or [inspect the Lean definitions](PhysicsLib/Frontiers.lean). Solutions supply proof steps only. Lean checks the original statement and every premise. The research questions include ongoing work beyond published existence and breakdown results.

After the [Lean setup](#conservation-laws-over-the-reals), try a verified solution, a feedback loop with JSONL candidates and a historical measurement comparison.

```sh
cargo build --locked --release
cargo run -- challenge gap challenges/solutions/gap.phy
python tools/proof_loop.py gap --seed challenges/seeds.jsonl
cargo run -- experiment challenges/hubble.phy challenges/hubble.csv
```

Run `python -m http.server 8080 --directory site` and open [the local documentation](http://localhost:8080). The English site includes tutorials, a language reference, the challenge board and instructions for local model adapters. To deploy to Netlify, connect the repository and publish `site` with no build command. The generated catalogue is committed. Proposals open a public GitHub issue draft for review.

## A first model

A spring has a simple analytical solution, so it makes a useful test of both the mathematics and the numerical solver.

```text
symbol mass = kg
symbol omega = Hz
state x = m
state v = m/s
rate x = v
rate v = -omega^2*x
conserve mass*(v^2 + omega^2*x^2)/2
```

Run the same [model](examples/spring.phy) through three commands.

```sh
cargo run -- derive examples/spring.phy
cargo run -- simulate examples/spring.phy scenarios/spring.txt
cargo run -- prove examples/spring.phy
```

The first computes the symbolic time derivative of energy. The second writes a numerical CSV trajectory. The third requires [Lean and Mathlib](#conservation-laws-over-the-reals) and checks a theorem about continuous time. Numerical drift and exact conservation can coexist.

## Verification at a glance

| Check | Coverage |
| --- | --- |
| Dimensional analysis | 350 equivalent expressions and 350 invalid mutations |
| Lean 4 | 22 generated theorems in 20 programs and four negative controls |
| Numerical accuracy | Five RK4 refinements against the exact solution |
| Experimental data | 100 historical speed-of-light measurements |

[Read the methodology and reproduce the results](benchmarks/README.md).

### Calculate with units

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

## From rotational symmetry to angular momentum

The last three lines of [the oscillator](examples/noether_rotation.phy) specify an infinitesimal rotation and a Lagrangian for two coordinates.

```text
symmetry x = -y
symmetry y = x
lagrangian x vx, y vy = mass*(vx^2 + vy^2 - omega^2*(x^2+y^2))/2
```

The compiler derives **mass (x vy - y vx)**. Lean checks that this quantity has the same value at any two times along every trajectory satisfying the stated equations. Doubling the stiffness in just one direction [breaks the symmetry](benchmarks/broken_rotation.phy).

```bash
cargo run -- derive examples/noether_rotation.phy
cargo run -- simulate examples/noether_rotation.phy scenarios/noether.txt
# After the Lean and Mathlib setup below
lake build PhysicsLib
cargo run -- prove examples/noether_rotation.phy
cargo run -- physlean examples/noether_rotation.phy > target/Dimensions.lean
lake env lean target/Dimensions.lean
```

[Read the formal assumptions](docs/physics.md) or explore [translation](examples/noether_translation.phy), [coupled energy](examples/coupled_energy.phy), [3D precession](examples/precession.phy) and [tensor rotation](examples/rotating_tensor.phy).

## Follow a wave around a ring

A single line, [`wave_ring 4`](examples/wave_ring.phy), expands to four equal masses coupled by springs. The last spring connects site 3 to site 0. Try a standing wave with two stationary nodes.

```bash
cargo run -- simulate examples/wave_ring.phy scenarios/wave_ring.txt
cargo run -- derive examples/wave_ring.phy
cargo run -- prove examples/wave_ring.phy
```

The compiler accepts a standalone `wave_ring N` with 3 to 8 sites. Set `mass` in kg, `omega` (the square root of stiffness divided by mass) in inverse seconds, and each displacement and velocity pair `q0`, `v0` through site N-1 in SI units. The proof checks total energy conservation in continuous time.

For a continuous string, [waveBalance](PhysicsLib/Wave.lean) proves a separate local result. The time derivative of energy density plus the spatial derivative of energy flux vanishes wherever the velocity and strain satisfy the string equations. The library makes no claim that the discrete chain converges to the string.

## Run a virtual experiment

Build with stable Rust 1.88 or newer. From the repository root, try two launches with the same initial velocity. The only change is the linear drag coefficient.

```sh
cargo run -- simulate examples/projectile.phy scenarios/vacuum.txt > vacuum.csv
cargo run -- simulate examples/projectile.phy scenarios/air.txt > air.csv
cargo run -- derive examples/projectile.phy
```

The model declares SI dimensions, states and their time derivatives. The scenario supplies each input once with `set`, a positive `step` in seconds and a `steps` count from 1 to 1,000,000. Simulations use fixed-step RK4. The initial state is row zero. CSV columns contain time, states in declaration-of-rate order, the observed value and its signed change since time zero. Planar components use names such as `position.x`. A trajectory does not certify a theorem.

Use [the local interactive notebook](docs/lab.html) to compare six analytical trajectories, time a pendulum and export measurements. Open the file locally in a browser. The notebook includes a time slider and runs offline.

## Bring your own measurements

```sh
cargo run -- experiment examples/michelson.phy data/morley.csv
cargo run -- experiment examples/pendulum.phy pendulum.csv
cargo run -- prove examples/pendulum_theory.phy
```

The first command processes [100 historical measurements](data/README.md). The second reads a file exported by the notebook. For the pendulum, use a small amplitude and measure from the pivot to the center of mass. Export full cycles with lengths in meters and elapsed times in seconds. The final command proves a conditional algebraic relation assuming the ideal small-angle period law. It makes no claim about the accuracy of your timing.

Experimental programs declare CSV columns with `input`, restrict fields with `positive` or `count`, and use `let` and `measure` to compute one scalar per row. An optional `reference` must have matching dimensions. Use simple, unquoted UTF-8 CSV with unique headers, decimal points and SI magnitudes. Extra columns are ignored. Use `-` instead of the filename to read stdin until EOF. The summary uses a one-pass sample variance. Sample spread is not a complete uncertainty budget.

## Build a proof from smaller theorems

[mechanics.phy](examples/mechanics.phy) proves a difference-of-squares lemma, reuses it with `use difference initial final`, and checks a `have` step before proving the work-energy relation. Named blocks declare real-valued symbols and dimension-checked premises. Calls to earlier lemmas must match all parameter dimensions. Any remaining premises are obligations in Lean. Run `lean` to see the translation or `prove` to check the whole file. The CLI requires an axiom report for each generated theorem and accepts only propext, Classical.choice and Quot.sound.

### Import a lemma from another file

[total_energy.phy](examples/total_energy.phy) imports [energy_bounds.phy](examples/energy_bounds.phy) from the same directory. Lean checks both declarations, including the intermediate step.

```text
import energy_bounds

# Use the imported inequality and a measured lower bound for potential energy.
theorem totalEnergyFloor
symbol mass = kg
symbol velocity = m/s
symbol potential = J
symbol floorEnergy = J
assume mass >= 0*kg
assume potential >= floorEnergy
use kineticNonnegative mass velocity
have mass*velocity^2/2 >= 0*J by grind
prove mass*velocity^2/2 + potential >= floorEnergy by linarith
end
```

Put imports before the first theorem. Names resolve to sibling `.phy` files, and cycles are rejected. Compare two quantities of the same dimensions with `==`, `<`, `<=`, `>` or `>=`. Named proofs support `ring`, `grind`, `linarith`, `nlinarith` and `positivity`. Inspect the generated source with `cargo run -- lean examples/total_energy.phy`.

## Derive the candidate before verifying it

```sh
cargo run -- derive examples/lagrange.phy
cargo run -- prove examples/lagrange.phy
cargo run -- derive examples/anisotropic.phy
```

For a single coordinate, `lagrangian x v = ...` checks that the supplied motion has x′ = v and satisfies the Euler–Lagrange equation as a polynomial identity. The Rust compiler constructs p = ∂L/∂v and E = vp − L, then generates a Lean proof obligation for conservation of E. It does not solve for the acceleration or formally verify the translation itself. Exact expansion has explicit size and integer limits. `derive` reports a symbolic residual even when conservation fails. Use `observe` for a measurement without proposing a theorem.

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
lake exe cache get Mathlib.Analysis.Calculus.ContDiff.Basic Mathlib.Analysis.Calculus.MeanValue Mathlib.Analysis.Calculus.Deriv.Mul Mathlib.Tactic.Ring Mathlib.Analysis.Calculus.Deriv.Pow Mathlib.Tactic.Linarith Mathlib.Tactic.Positivity Mathlib.Analysis.Normed.Field.Lemmas Mathlib.Tactic.FinCases Mathlib.Algebra.BigOperators.Fin Mathlib.Data.Fin.VecNotation
lake build PhysicsLib
cargo run -- lean examples/gravity_energy.phy
cargo run -- prove examples/gravity_energy.phy
cargo run -- prove examples/oscillator.phy
cargo run -- prove examples/wrong_energy.phy  # expected failure
```

[Remove the factor of 1/2](examples/wrong_energy.phy) and the derivative becomes −mgv, which need not vanish. [The harmonic oscillator](examples/oscillator.phy) uses the same compiler to prove conservation of energy per unit mass.

The dynamics fragment accepts signed integer coefficients, addition, subtraction, multiplication and division by positive integer literals. Declare exactly one rate per state and finish with an observation, conservation claim or Lagrangian. A proof is conditional on the differential equations. It establishes neither existence of solutions nor experimental validity. The Rust translator and dimensional checks remain trusted.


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

Here `psi.x` and `psi.y` represent the real and imaginary parts. The compiler expands a `vector2` into two real functions with matching dimensions. Give both rates on one line, separated by a comma. A final `conserve dot a b` uses the Euclidean dot product, while `conserve det a b` uses the signed 2D determinant. Both are scalar claims.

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


## Try it

Install [Rust](https://rustup.rs/) 1.88 or newer. Clone the repository and run the tests, including a native compilation of the example.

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

## Language v0.2-dev

```text
let distance = 10 * m
let duration = 2 * s
let speed = distance / duration
print speed
```

One statement per line. Spaces around operators are optional. Start comments with #. Names begin with an ASCII letter and continue with letters, digits or underscores. Bindings are immutable. Unit names are case-sensitive.

| Group | Symbols |
| --- | --- |
| SI base | `kg m s A K mol cd` |
| Mechanics and frequency | `N Pa J W Hz` |
| Electricity and magnetism | `C V ohm T F` |

Multiplication and division precede addition and subtraction, with left associativity. Parentheses group expressions. Literal powers from 0 to 32 bind more tightly than unary minus. The limit is 256 tokens per expression.

Numerical programs currently use scalars. The dynamics proof backend supports Cartesian vectors and rank-two tensors in two and three dimensions. The numerical backend also supports sqrt with even SI exponents and dimensionless sin, cos and exp. Unit conversion is explicit.

## How it works

The compiler tracks integer exponents in the order [kg, m, s, A, K, mol, cd]. Products add exponents and quotients subtract them. Addition and subtraction require identical dimensions. Try `let bad = m + s` to see a line-numbered error. Calculations use f64 and generated programs reject non-finite bindings at runtime.

## Research roadmap

- Extend Cartesian contractions to general index notation.
- Extend conservation proofs to bounded time intervals.
- Add adaptive time steps and verified error bounds.
- Propagate measurement uncertainties through derived quantities. Evaluate agent-proposed hypotheses on held-out data.

The numerical backend generates Rust. The symbolic and dynamics backends generate Lean proofs. Measurement analysis is a separate experimental data path.

## Contributing

See the [contribution guide](CONTRIBUTING.md) for examples, tests and reporting requirements.

## License

[MIT](LICENSE).
