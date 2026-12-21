# Task: falling-mass-measure (sample)

Family: measure. Field: mechanics.

## Instruction (what the agent sees)

Port `the michelson.phy experiment pattern (input/measure/reference)` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
cargo run -- experiment solution.phy data/fall_public.csv
```

Frozen tolerance: per-row g within 1e-9 of 9.81 m/s^2 on public rows; mean within 1e-5 on holdout rows.

## Hidden checks (private)

Holdout holdout/fall_holdout.csv (t=6..10 s, g=9.81 exact); decoy columns ignored; SI magnitudes required.

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `the michelson.phy experiment pattern (input/measure/reference)` with parametric hidden conditions.
