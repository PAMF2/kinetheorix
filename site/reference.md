# CLI reference

Look up commands, required inputs, output formats and tool dependencies.

## Command index

Use `cargo run -- COMMAND` from the project root, or call the release executable directly. The examples use the Cargo form so changes to Rust source are compiled automatically.

| Command | Inputs | Output |
|---|---|---|
| `check` | FILE | Syntax and dimension check |
| `emit` | FILE | Rust for a numeric program |
| `derive` | FILE | Symbolic derivative and residuals |
| `simulate` | FILE SCENARIO | RK4 trajectory as CSV |
| `experiment` | FILE CSV | Measurement statistics |
| `lean` | FILE | Generated Lean source |
| `prove` | FILE | Lean verification and axiom report |
| `physlean` | FILE | Lean dimension conversions |
| `challenge` | Optional ID and solution | Goal, Lean source or proof verdict |

## Numeric and symbolic programs

```sh
cargo run -- check examples/fall.phy
cargo run -- emit examples/fall.phy
cargo run -- derive examples/spring.phy
```

A successful dimension check does not run Lean. A nonzero symbolic derivative can be a valid calculation. Inspect the result before inferring conservation.

## Simulations and data

```sh
cargo run -- simulate examples/projectile.phy scenarios/air.txt
cargo run -- experiment examples/michelson.phy data/morley.csv
```

The second argument is a scenario for simulation and a CSV file or `-` for an experiment. See [simulation](dynamics.html) and [measurements](experiments.html).

## Proofs and exports

```sh
cargo run -- lean examples/mechanics.phy
cargo run -- prove examples/mechanics.phy
cargo run -- physlean examples/noether_rotation.phy
```

Only `prove` runs Lean here. [Install the toolchain](install.html#set-up-lean) before verification. The compiler generates source locally for the two export commands.

## Challenge modes

```sh
cargo run -- challenge
cargo run -- challenge gap
cargo run -- challenge gap --lean
cargo run -- challenge gap challenges/solutions/gap.phy
cargo run -- challenge gap challenges/solutions/gap.phy --lean
```

Replace the ID with a .phy path to work on a community goal. The `--lean` flag prints a statement or proof without running Lean. Parse and verification failures return a nonzero exit code.
