# Task: broken-rotation (sample)

Family: break. Field: classical mechanics.

## Instruction (what the agent sees)

Port `benchmarks/broken_rotation.phy` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
cargo run -- derive solution.phy fails
```

Frozen tolerance: symbolic symmetry check must FAIL on anisotropic stiffness.

## Hidden checks (private)

Agent must localize the y-stiffness factor 2 as symmetry breaker.

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `benchmarks/broken_rotation.phy` with parametric hidden conditions.
