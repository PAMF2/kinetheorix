# Create a challenge

Publish a practice exercise or propose a research question with a clear acceptance criterion.

## Choose a track

Use the [proposal form](submit.html) for a reviewed GitHub issue, or contribute the files directly via a pull request. Research questions require sources and an explicit criterion for progress. A practice exercise requires a compilable statement.

## Create an exercise

Create a folder such as `challenges/community/speed-square`. Use a unique lowercase slug beginning with a letter. Place these two files inside it.

### info.json

```json
{
  "title": "A squared speed",
  "field": "Mechanics",
  "author": "your-handle",
  "description": "Prove nonnegativity for real velocities."
}
```

### goal.phy

```phy
theorem squareSpeed
symbol velocity = m/s
goal velocity^2 >= 0*m^2*Hz^2
```

Earlier lemmas require complete proofs. End the final declaration with a single goal and omit `end`. Optionally put a proof in `solutions/HANDLE.phy`.

## Validate and publish

```sh
cargo build --locked --release
python tools/catalog.py
python tools/catalog.py --verify
```

Commit the new folder and generated `site/catalog.js`. CI compiles propositions, checks submitted proofs and detects a stale catalogue. An exercise without an accepted submission is listed as unsolved in this repository.

## Propose research

For a research listing, add an entry to `challenges/research.json`. Document the current literature, the precise scope of your question and what would count as a proof, counterexample or measurement.

For native Lean work, add a module to `PhysicsLib` and import it in `PhysicsLib.lean`. Use `def` with type `Prop` for an open target. Add a theorem and its axiom report only when you have a proof. Update the audit count in `benchmarks/run.py` for verified additions.

For experiments, document provenance, licensing, calibration, uncertainties and a reproducible command. Reviewers evaluate scientific claims separately from compilation.
