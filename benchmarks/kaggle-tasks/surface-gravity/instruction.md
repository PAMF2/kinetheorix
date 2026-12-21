# Task: surface-gravity (sample)

Family: model. Field: astrophysics.

## Instruction (what the agent sees)

Port `examples/gravity.phy` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
cargo run -- emit solution.phy; acceleration prints reference value
```

Frozen tolerance: acceleration = 9.819973426224687 m/s^2 within 1e-9.

## Hidden checks (private)

Mutated G/mass/radius; hardcoded-output rejection.

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `examples/gravity.phy` with parametric hidden conditions.
