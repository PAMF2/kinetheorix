# Troubleshooting

Reproduce common failures and isolate the step that needs attention.

## Missing tools

Run the following in the repository root.

```sh
cargo --version
lake --version
lake env lean --version
```

If Cargo is unavailable, install Rust and reopen the terminal. If Lake is missing, install Elan. If Lean reports an unknown module, fetch the [pinned cache](install.html#set-up-lean) and run `lake build PhysicsLib`.

## Incompatible dimensions

```sh
cargo run -- check examples/invalid.phy
```

`line 3: incompatible dimensions m and s` means addition was attempted between a length and a duration. If calculating a speed, divide the quantities instead.

## Division requires a positive integer

In a real polynomial proof, `m/s` is valid in a unit declaration, but `0*m/s` divides a symbolic expression by a unit. Write `0*m*Hz` to give zero the same dimension without symbolic division. Multiplying through a physical denominator can introduce extra solutions when it is zero. State the necessary assumptions.

## Broken symmetry

```sh
cargo run -- derive benchmarks/broken_rotation.phy
```

The diagnostic names a nonzero first variation. Compare both stiffness coefficients and the corresponding accelerations with the [symmetric model](symmetry.html). A broken symmetry can be the correct physical outcome.

## Unsolved goals

```sh
cargo run -- derive examples/wrong_energy.phy
```

The residual is `-gravity*mass*speed`. This candidate fails to cancel the change in potential energy. Compare it with `examples/gravity_energy.phy`. When a residual is zero but Lean still fails, inspect the generated source and any unmet premises.

## Invalid submission

If the compiler expects `have`, `use` or `finish`, check whether you copied the statement into the solution. Keep the goal in a separate file. Follow the [collision walkthrough](solutions.html).

## CSV errors

Check for duplicate headers, inconsistent column counts, missing values, nonpositive constrained values or fractional counts. Compare your first few rows with the [pendulum example](experiments.html).
