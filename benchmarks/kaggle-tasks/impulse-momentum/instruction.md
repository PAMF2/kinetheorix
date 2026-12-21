# Task: impulse-momentum (sample)

Family: prove. Field: mechanics.

## Instruction (what the agent sees)

Port `examples/impulse.phy` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
cargo run -- prove solution.phy
```

Frozen tolerance: F*dt = m*vf - m*vi from stated assumptions.

## Hidden checks (private)

Mutated assumption set; proof must cite premises, not smuggle them.

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `examples/impulse.phy` with parametric hidden conditions.
