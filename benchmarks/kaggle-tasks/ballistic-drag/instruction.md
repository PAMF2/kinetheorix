# Task: ballistic-drag (sample)

Family: model. Field: mechanics.

## Instruction (what the agent sees)

Port `examples/projectile.phy` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
cargo run -- simulate solution.phy scenarios/vacuum.txt; cargo run -- simulate solution.phy scenarios/air.txt
```

Frozen tolerance: vacuum vs air trajectories diverge; vacuum apogee within 1e-6 m of analytic.

## Hidden checks (private)

Hidden drag coefficients and launch speeds; observe column checked.

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `examples/projectile.phy` with parametric hidden conditions.
