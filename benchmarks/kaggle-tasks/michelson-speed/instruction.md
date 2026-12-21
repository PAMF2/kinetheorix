# Task: michelson-speed (sample)

Family: measure. Field: optics.

## Instruction (what the agent sees)

Port `examples/michelson.phy` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
cargo run -- experiment solution.phy data/morley.csv
```

Frozen tolerance: mean and sample SD agree with Python within 1e-5 m/s over 100 rows.

## Hidden checks (private)

Holdout holdout/morley_holdout.csv (seed-42 resample, 50 rows); km/s-minus-299000 encoding must be decoded from file.

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `examples/michelson.phy` with parametric hidden conditions.
