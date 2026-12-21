# Task: wave-ring-4 (sample)

Family: prove. Field: waves.

## Instruction (what the agent sees)

Port `examples/wave_ring.phy` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
cargo run -- simulate solution.phy scenarios/wave_ring.txt; cargo run -- prove solution.phy
```

Frozen tolerance: positions within 1e-8 m of (a,0,-a,0), energy within 1e-9 J of 2 J over 1001 samples.

## Hidden checks (private)

Hidden 3-8 site rings; standing-wave nodes mutated.

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `examples/wave_ring.phy` with parametric hidden conditions.
