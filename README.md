# Kinetheorix

Kinetheorix is an experimental physics language that checks dimensions at compile time and generates standalone Rust. It has no third-party dependencies.

What can a compiler tell you about a physics equation before you run it?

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
line 3: incompatible dimensions [0, 1, 0] and [0, 0, 1] [kg,m,s]
```

There is a more interesting mistake the compiler **cannot** catch. Delete the division by two from the kinetic energy equation. The answer doubles, and the dimensions still check out. Establishing the correct factor requires reasoning from the physical model. That gap motivates the longer-term work on formal proofs.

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

One statement per line. Separate tokens with spaces. Start comments with #. Names begin with an ASCII letter and continue with letters, digits or underscores. Bindings are immutable. Units kg, m and s are predefined. Multiplication and division precede addition and subtraction, with left associativity. Use intermediate names for grouping.

Parentheses, unit conversions and vectors are outside v0.1.

## How it works

The compiler tracks integer exponents in the order [kg, m, s]. Products add exponents and quotients subtract them. Addition and subtraction require identical dimensions. Try `let bad = m + s` to see a line-numbered error. Calculations use f64 and generated programs reject non-finite bindings at runtime.

## Research roadmap

- Introduce a typed expression tree shared by all backends and extend to seven SI bases.
- Represent assumptions explicitly and export proof obligations to Lean 4.
- Add time evolution and test integrators against analytic solutions.
- Track observations and uncertainties separately from predictions. Evaluate agent-proposed hypotheses on held-out data.

Only dimensional checking and numerical code generation are implemented. Matching dimensions alone cannot establish a physical law.

## License

[MIT](LICENSE).
