# Task: sound-wavelength (sample)

Family: model. Field: acoustics.

## Instruction (what the agent sees)

Port `examples/waves.phy` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
cargo run -- emit solution.phy; wavelength prints 0.686 m
```

Frozen tolerance: wavelength = 0.686 m exact.

## Hidden checks (private)

Mutated speed/frequency; hardcoded-output rejection.

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `examples/waves.phy` with parametric hidden conditions.
