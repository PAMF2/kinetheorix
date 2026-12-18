# Benchmarks

Run from the repository root with Rust 1.88+ and Python 3.10+. Both commands build the locked release binary. The second also needs the [Lean and Mathlib setup](../README.md#conservation-laws-over-the-reals).

```sh
python benchmarks/run.py
python benchmarks/run.py --proofs
```

Every push and pull request runs the first suite on Windows and Linux. The Linux proof job checks the emitted Lean and uploads it with the verification report. See [CI runs and artifacts](https://github.com/PAMF2/kinetheorix/actions/workflows/ci.yml). A failing case exits nonzero. Wall-clock timings have no pass threshold.

## Correctness and numerical accuracy

| Suite | Construction | Pass condition |
| --- | --- | --- |
| SI dimensions | 10 derived units × 7 base units × 5 powers × 2 variants | Accept 350 equal dimensions. Reject 350 one-exponent mutations with the expected diagnostic |
| Oscillator | RK4 with 10, 20, 40, 80 and 160 steps over one second | Position convergence order between 3.75 and 4.25 at each refinement, final maximum error below 2 × 10⁻¹¹ m |
| Michelson | 100 historical measurements | Mean and sample SD agree with independent Python calculations within 10⁻⁵ m/s |
| Formal verification | 20 programs, 22 theorem declarations including one imported lemma | Lean succeeds and each declaration reports only allowed axioms |
| Negative controls | False identity, wrong energy, false intermediate step with a true conclusion, reversed balance sign | Translation succeeds, Lean proof fails with the expected diagnostic |

The 700 dimensional checks are generated regression cases, not 700 independent physics theorems. The theorem suite tests known examples, not discovery of new physics. It measures the Kinetheorix pipeline, not performance relative to Lean itself.

The proof job separately audits nine library results and seven SI round trips for the rotation model. The numerical job checks every sample of a 1,000-step orbit against angular momentum 2 (absolute error below 1e-9 in SI units). A second oscillator with unequal stiffness must fail the symbolic symmetry check.

The four-site wave test samples 1,001 times over ten seconds. With unit mass and coupling frequency, the exact displacements in meters are (a, 0, -a, 0) where a = cos(sqrt(2) t). Every position must be within 1e-8 m and total energy within 1e-9 J of 2 J.

The FPUT current test estimates the initial slope using the second-order forward difference on three RK4 samples spaced 0.0001 s apart. Its tolerance is 1e-6 W/s around the exact slope of 1.5 W/s. The derivative law and its evaluation at the specified state have separate Lean checks.

## Historical continuous integration snapshot

[CI run 50196914329](https://github.com/PAMF2/kinetheorix/actions/runs/50196914329) tested commit [a3c1e4f](https://github.com/PAMF2/kinetheorix/commit/a3c1e4f579dc01877d6b577216cc5e0c5a74c281). The raw reports are preserved here so that they remain readable after the run artifacts expire.

- [Lean outcomes and individual timings](reference/proofs.json)
- [Linux accuracy and latency](reference/linux.json)
- [Windows accuracy and latency](reference/windows.json)

The runners have different environments. These results describe each run independently.

## Local reference run

[Raw Windows x64 results](windows-baseline.json) include the Rust toolchain and all five step sizes. The oscillator starts at x = 1 m, v = 0 with angular frequency 1 rad/s and mass 2 kg. At each sampled time we compare to cos(t) and −sin(t). The reported order is log₂ of the ratio of successive maximum absolute position errors.

| Steps | Max position error (m) | Observed order | Max energy drift (J) |
| ---: | ---: | ---: | ---: |
| 10 | 6.61e-7 | — | 1.39e-7 |
| 20 | 4.26e-8 | 3.956 | 4.34e-9 |
| 40 | 2.70e-9 | 3.979 | 1.36e-10 |
| 80 | 1.70e-10 | 3.990 | 4.24e-12 |
| 160 | 1.07e-11 | 3.995 | 1.33e-13 |

The reference run recorded a 21.57 ms median for a 1,000-step simulation. The CLI measurements include process startup, file access and captured output. Each command runs once to warm up, then 21 times. We report the median and nearest-rank 95th percentile. Use repeated runs on the same hardware for comparisons. Lean timings are single runs and include environment setup per invocation.

## Inspect the proof boundary

`target/proofs.json` records the checked names and rejection cases. Files in `target/lean-sources/` can be checked individually with `lake env lean target/lean-sources/total_energy.lean`. The Rust translator, SI units and correspondence between a model and the physical system remain outside Lean's proof. A failed tactic alone does not disprove a claim.
