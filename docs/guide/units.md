## Calculate with units

A numeric program binds values with `let` and selects output with `print`. In the following example, an object starts from rest and falls for three seconds under constant acceleration.

{{examples/fall.phy}}

```sh
cargo run -- check examples/fall.phy
cargo run -- emit examples/fall.phy
```

`emit` prints Rust code. To run it in a POSIX shell, compile the generated file after building the project.

```sh
cargo run -- emit examples/fall.phy > target/fall.rs
rustc target/fall.rs -o target/fall
./target/fall
```

The predicted speed is 29.43 m/s. A calculation with numeric constants makes no claim about other initial conditions.

## Unit rules

| Operation | Requirement | Example |
|---|---|---|
| Add or subtract | Equal dimensions | `2*m + 3*m` |
| Multiply | Add dimension exponents | `3*N*2*m` |
| Divide numeric values | Subtract dimension exponents | `12*m/(3*s)` |
| Square root | Even exponents | `sqrt(4*m^2)` |
| sin, cos, exp | Dimensionless input | `cos(0)` |

Convert input scales explicitly. For example, write `72*1000*m/(3600*s)` for 72 km/h. In real proofs use `0*m*Hz` for zero velocity because symbolic division is restricted. See [syntax](syntax.html) for the complete unit list.

## Diagnose a mismatch

{{examples/invalid.phy}}

```sh
cargo run -- check examples/invalid.phy
```

The expected error is `line 3: incompatible dimensions m and s`. If you intended to calculate speed, replace the sum with `distance/duration`.
