# Task: resistive-load (sample)

Family: model. Field: dc circuits.

## Instruction (what the agent sees)

Port `examples/circuits.phy` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
cargo run -- emit solution.phy; power prints 48 kg m^2 s^-3
```

Frozen tolerance: power = 48 W exact.

## Hidden checks (private)

Mutated voltage/resistance; hardcoded-output rejection.

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `examples/circuits.phy` with parametric hidden conditions.
