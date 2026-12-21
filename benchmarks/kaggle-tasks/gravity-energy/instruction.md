# Task: gravity-energy (sample)

Family: prove. Field: mechanics.

## Instruction (what the agent sees)

Port `examples/gravity_energy.phy` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
cargo run -- prove solution.phy
```

Frozen tolerance: E(a) = E(b) for any two real times; Lean ring + is_const_of_deriv_eq_zero.

## Hidden checks (private)

Doubled kinetic term must fail with expected diagnostic.

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `examples/gravity_energy.phy` with parametric hidden conditions.
