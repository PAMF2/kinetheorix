# Task: spring-energy (sample)

Family: prove. Field: mechanics.

## Instruction (what the agent sees)

Port `examples/spring.phy` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
cargo run -- simulate solution.phy scenarios/spring.txt; cargo run -- prove solution.phy
```

Frozen tolerance: same as oscillator-energy; Lean allows only propext, Classical.choice, Quot.sound.

## Hidden checks (private)

Variant scenarios/spring-fast.txt (mass=2, omega=2) must match analytic trajectory; missing 1/2 factor must fail proof.

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `examples/spring.phy` with parametric hidden conditions.
