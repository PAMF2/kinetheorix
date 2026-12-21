# Task: point-illuminance (sample)

Family: model. Field: photometry.

## Instruction (what the agent sees)

Port `examples/light.phy` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
cargo run -- emit solution.phy; illuminance prints 25 m^-2 cd
```

Frozen tolerance: illuminance = 25 lx exact.

## Hidden checks (private)

Mutated intensity/distance; hardcoded-output rejection.

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `examples/light.phy` with parametric hidden conditions.
