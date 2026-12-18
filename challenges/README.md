# Physics challenges

[Browse the research questions](research.json) · [Lean definitions](../PhysicsLib/Frontiers.lean) · [Propose a problem](https://github.com/PAMF2/kinetheorix/issues/new?title=%5BChallenge%5D%20) · [Solution examples](solutions)

## Choose a contribution

| Track | What to contribute | What the verifier can establish |
| --- | --- | --- |
| [FPUT transport](https://arxiv.org/abs/2602.15512) | Investigate the large-system exponent. | [Exact derivative and initial slope](../site/transport.md) for a four-site ring. |
| [Pyrochlore magnet](https://arxiv.org/abs/2509.13746) | Compare symmetry breaking and spin liquid proposals. | Research proposal only. |
| [Black hole evaporation](https://arxiv.org/abs/2305.01617) | Construct a recovery map in a specified model. | Research proposal only. |
| [Spin-2 chain](https://arxiv.org/abs/2611.11049) | Check the construction of the finite Hamiltonian. Investigate a uniform gap on large even rings. The cited proof concerns spin 1. | The type of `SpinTwo.uniformGap`. No proof of this target is included. |
| [Unforced periodic flow](https://github.com/openai/NavierStokesAndEuler) | Study zero external forcing in [alternative B](https://www.claymath.org/wp-content/uploads/2022/06/navierstokes.pdf). The linked solutions cover forced breakdown in C and D. | The definition of `unforcedGlobal` and the constant velocity special case. |
| [Yang–Mills spectrum](https://github.com/yang-mills-group/OpenAI-YM-20261104) | Connect a physical Hamiltonian to a positive gap. The existence result leaves this question open. | An abstract spectral criterion and a soft-mode obstruction. No QFT construction is imported. |
| [Hubble comparison](hubble.csv) | Compare covariance models for the rounded historical estimates from [SH0ES](https://arxiv.org/abs/2112.04510) and [Planck](https://arxiv.org/abs/1807.06209). All columns use km/s/Mpc. | A numeric regression for independent errors. |
| [Baryon asymmetry](https://home.cern/science/physics/antimatter/) | Predict an abundance and state how to falsify the mechanism. | Algebraic checks on a proposed model. |
| [Dark matter](https://lz.lbl.gov/) | Reproduce a xenon exclusion point including backgrounds. | Conditional kinematics and numerical comparisons. |

Research status is scoped to the cited work. Please link newer results or corrections. A research listing is a question, never an axiom. An unsolved exercise means the repository has no submission yet.

## Run a challenge

After [setup](../README.md#conservation-laws-over-the-reals), run these commands from the repository root.

```sh
cargo build --locked --release
cargo run -- challenge
cargo run -- challenge gap
cargo run -- challenge gap solutions.phy --lean
cargo run -- challenge gap solutions.phy
```

For the last two commands save this as `solutions.phy`.

```text
use lowerBound vacuum first bound by linarith
finish by linarith
```

The compiler instantiates lowerBound with the three declared symbols. Lean checks each premise and the final step. A submission can use have, use and a single final finish by. It cannot supply assumptions or replace the goal.

## Add an exercise

1. Copy [the Doppler folder](community/doppler) to `challenges/community/your-slug`. Use a unique lowercase slug. Supply a title, field, author and description in info.json.
2. Write the assumptions and one final goal in goal.phy. Earlier theorem blocks require proofs and end. The last block ends with goal and no end. Inspect the generated proposition with `cargo run -- challenge challenges/community/your-slug/goal.phy --lean`.
3. To contribute a proof add `solutions/HANDLE.phy` inside that folder. Test with `cargo run -- challenge challenges/community/your-slug/goal.phy challenges/community/your-slug/solutions/HANDLE.phy`. Leave the statement intact.
4. Run `python tools/catalog.py` then `python tools/catalog.py --verify`. Commit your files and site/catalog.js. Open a pull request explaining the result, any AI assistance and the source of the problem. Reviewers check consistency and physical interpretation. CI checks every submitted proof. Deploy the reviewed main branch.

## AI-assisted proof search

```sh
python tools/proof_loop.py gap --seed challenges/seeds.jsonl
python tools/proof_loop.py gap --attempts 1
```

The first seed attempts to change assumptions. The next is a valid proof. Successful proofs are replayed by statement hash and checked again. A trusted adapter supplied after `--model` reads JSON from stdin and emits only proof steps. See [the adapter protocol and CSV tutorial](../site/ai.html). Review source before running any external program. An accepted proof is evidence about its formal statement only.
