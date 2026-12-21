# Task: spin-precession (sample)

Family: prove. Field: electromagnetism.

## Instruction (what the agent sees)

Port `examples/precession.phy` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
cargo run -- derive solution.phy; cargo run -- prove solution.phy
```

Frozen tolerance: |spin|^2 conserved; Lean discharges dot-product obligation.

## Hidden checks (private)

Mutated omega axis; non-conservative variant must fail.

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `examples/precession.phy` with parametric hidden conditions.
