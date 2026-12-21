# Task: pendulum-gravity (sample)

Family: measure. Field: mechanics.

## Instruction (what the agent sees)

Port `examples/pendulum.phy` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
cargo run -- experiment solution.phy data/pendulum_public.csv
```

Frozen tolerance: g within 1e-4 m/s^2 of 9.80665 on small-amplitude rows.

## Hidden checks (private)

Holdout holdout/pendulum_holdout.csv (L=0.75/1.5/2.5, g within 1e-4); large-amplitude rows excluded by theory scope.

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `examples/pendulum.phy` with parametric hidden conditions.
