# Task: photon-energy (sample)

Family: model. Field: quantum physics.

## Instruction (what the agent sees)

Port `examples/photon.phy` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
cargo run -- emit solution.phy; energy prints 3.313035075e-19 kg m^2 s^-2
```

Frozen tolerance: energy = 3.313035075e-19 J within 1e-27.

## Hidden checks (private)

Mutated frequency; hardcoded-output rejection.

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `examples/photon.phy` with parametric hidden conditions.
