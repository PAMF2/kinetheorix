# Task: oscillator-energy (sample)

Family: prove. Field: mechanics.

## Instruction (what the agent sees)

Port `examples/oscillator.phy` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
cargo run -- derive solution.phy; cargo run -- prove solution.phy
```

Frozen tolerance: Lean proves E(a) = E(b) for any two real times; only propext, Classical.choice, Quot.sound.

## Hidden checks (private)

Mutated omega; one-exponent dimension mutations rejected. (Numerical trajectory is covered by spring-energy with scenarios/spring.txt.)

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `examples/oscillator.phy` with parametric hidden conditions.
