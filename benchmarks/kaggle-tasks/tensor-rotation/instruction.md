# Task: tensor-rotation (sample)

Family: prove. Field: continuum mechanics.

## Instruction (what the agent sees)

Port `examples/rotating_tensor.phy` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
cargo run -- derive solution.phy; cargo run -- prove solution.phy
```

Frozen tolerance: contract(stress,stress) conserved under infinitesimal orthogonal frame change.

## Hidden checks (private)

Non-orthogonal frame variant must fail derive.

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `examples/rotating_tensor.phy` with parametric hidden conditions.
