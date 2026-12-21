# Task: coupled-masses (sample)

Family: prove. Field: mechanics.

## Instruction (what the agent sees)

Port `examples/coupled_energy.phy` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
cargo run -- derive solution.phy; cargo run -- prove solution.phy
```

Frozen tolerance: Lagrangian conservation obligation discharges in Lean.

## Hidden checks (private)

Mutated coupling; asymmetric stiffness must fail derive.

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `examples/coupled_energy.phy` with parametric hidden conditions.
