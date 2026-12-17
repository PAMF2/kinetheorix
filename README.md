# Kinetheorix

A small compiler for physics calculations. It checks dimensions before emitting standalone Rust. The generated program uses only the standard library.

## Try it

Install stable Rust (edition 2024). From the repository root in Bash:

```sh
cargo build --release --locked
cargo test
cargo run -- check examples/fall.phy
cargo run -- emit examples/fall.phy > target/fall.rs
rustc target/fall.rs -o target/fall
./target/fall
```

In Windows PowerShell use these last three commands instead:

```powershell
cargo run -- emit examples/fall.phy | Set-Content -Encoding ascii target/fall.rs
rustc target/fall.rs -o target/fall.exe
.\target\fall.exe
```

The example models a 2 kg mass falling from rest for three seconds under constant gravity without drag. Expect about 29.43 m/s, 19.62 N and 866.12 J, expressed in base units.

## Language v0.1

```text
let distance = 10 * m
let duration = 2 * s
let speed = distance / duration
print speed
```

One statement per line. Separate tokens with spaces. Start comments with #. Names begin with an ASCII letter and continue with letters, digits or underscores. Bindings are immutable. Units kg, m and s are predefined. Multiplication and division precede addition and subtraction, with left associativity. Use intermediate names for grouping.

The compiler tracks integer exponents in the order [kg, m, s]. Products add exponents and quotients subtract them. Addition and subtraction require identical dimensions. Try `let bad = m + s` to see a line-numbered error. Calculations use f64 and generated programs reject non-finite bindings at runtime.

## Research roadmap

- Introduce a typed expression tree shared by all backends and extend to seven SI bases.
- Represent assumptions explicitly and export proof obligations to Lean 4.
- Add time evolution and test integrators against analytic solutions.
- Track observations and uncertainties separately from predictions. Evaluate agent-proposed hypotheses on held-out data.

Only dimensional checking and numerical code generation are implemented. Matching dimensions alone cannot establish a physical law.

