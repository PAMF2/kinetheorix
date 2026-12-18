# Overview

Choose a path through the physics language, from checking a unit to submitting a machine-checked proof.

## Start here

Kinetheorix reads a text file of physical quantities and equations. You can run the same model through a dimensional check, a numerical solver and a formal proof. Each answers a different question.

<div class="paths">
<a href="install.html"><b>01 / Install</b><strong>Set up your tools →</strong>Build Rust and check your first file.</a>
<a href="quickstart.html"><b>02 / Quickstart</b><strong>Prove a spring law →</strong>Follow a model from rates to Lean.</a>
<a href="experiments.html"><b>03 / Experiments</b><strong>Bring measurements →</strong>Turn CSV columns into quantities.</a>
<a href="solutions.html"><b>04 / Challenges</b><strong>Submit a proof →</strong>Solve a fixed goal with one line.</a>
</div>

## Choose a workflow

| I want to… | Start with | Result |
|---|---|---|
| Catch a unit error | [Quantities](units.html) | A diagnostic with a line number |
| Prove a nonzero derivative | [Energy transport](transport.html) | An exact rate of change |
| Plot a trajectory | [Simulation](dynamics.html) | A CSV time series |
| Derive a conserved quantity | [Symmetries](symmetry.html) | A charge and its derivative |
| Reuse a result | [Theorems](theorems.html) | A checked lemma |
| Connect a model | [AI proof loop](ai.html) | Proof attempts and diagnostics |
| Find a problem | [Challenges](challenges.html) | An exercise or research question |

## Understand the evidence

A dimensionally correct energy formula can still be wrong. A simulation can conserve energy over one run by coincidence. A Lean proof establishes the emitted claim for every trajectory satisfying its hypotheses.

[Inspect a proof](verification.html) to see where assumptions enter. For a compact index of the documentation, open [llms.txt](llms.txt).
