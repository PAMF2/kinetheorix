# Contributing to Kinetheorix

Use English for code comments, diagnostics, examples, documentation, benchmark reports, commit messages and pull requests.

## Documentation

Edit the Markdown in `docs/guide` and its navigation.json. The documentation builder inlines model files and writes static HTML, downloadable Markdown and the search index to `site`. Commit both source and generated pages. Use Python 3.11+ for the docs toolchain.

```sh
python -m pip install -r docs/guide/requirements.txt
python tools/build_docs.py
python tools/build_docs.py --check
python -m pip install playwright
python -m playwright install chromium
python tools/check_site.py
```

## Challenge submissions

Follow the [fixed-goal and research contribution guide](challenges/README.md). Keep statement changes separate from solution submissions. Reviewers should verify prior work, assumptions, attribution and mathematical scope before merging. Open propositions are excluded from proof counts.

## A physics contribution

1. State the units, assumptions and domain of validity. Give a reference solution or a source for measurements.
2. Add a small runnable program in `examples/`. Include an adversarial case such as a missing premise, wrong sign or inconsistent unit.
3. For formal claims, inspect `cargo run -- lean examples/your_model.phy`. Confirm that the generated theorem says what the physics requires. Check it with `prove`. Only verified declarations belong in the theorem count.
4. For a numerical change, state a tolerance and compare with an independent calculation. Report step size and units. Keep machine-dependent latency separate from correctness.
5. For experimental data, document provenance, encoding, any transformations and limitations. Keep personal measurements and notes local unless they are intentionally shared.

## Before opening a pull request

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
python benchmarks/run.py
python benchmarks/run.py --proofs
```

The last command requires the [Lean setup](README.md#conservation-laws-over-the-reals). See [benchmark methodology](benchmarks/README.md). If something fails, include the command, expected result and a minimal example.
