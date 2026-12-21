# Task: ideal-gas (sample)

Family: model. Field: thermodynamics.

## Instruction (what the agent sees)

Port `examples/gas.phy` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
cargo run -- emit solution.phy; pressure prints 249420 kg m^-1 s^-2
```

Frozen tolerance: pressure = 249420 Pa exact.

## Hidden checks (private)

Mutated amount/temperature/volume; hardcoded-output rejection.

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `examples/gas.phy` with parametric hidden conditions.
