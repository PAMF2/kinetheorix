# Task: lagrange-oscillator (sample)

Family: prove. Field: classical mechanics.

## Instruction (what the agent sees)

Port `examples/lagrange.phy` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
cargo run -- derive solution.phy; cargo run -- prove solution.phy
```

Frozen tolerance: E = v*p - L conserved; polynomial identity residual zero.

## Hidden checks (private)

Non-autonomous Lagrangian variant must report nonzero residual.

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `examples/lagrange.phy` with parametric hidden conditions.
