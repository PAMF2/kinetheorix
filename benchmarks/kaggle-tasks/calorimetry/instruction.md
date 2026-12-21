# Task: calorimetry (sample)

Family: model. Field: thermodynamics.

## Instruction (what the agent sees)

Port `examples/heat.phy` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
cargo run -- emit solution.phy; heat prints 41840 kg m^2 s^-2
```

Frozen tolerance: heat = 41840 J exact.

## Hidden checks (private)

Mutated mass/capacity/change; hardcoded-output rejection.

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `examples/heat.phy` with parametric hidden conditions.
