# AI proof loop

Use a local generator to propose proof steps, learn from diagnostics and replay accepted proofs.

## Run a controlled example

Complete [installation](install.html), including Lean. Use the supplied candidates to try the feedback loop without a model or API key.

```sh
cargo build --locked --release
python tools/proof_loop.py gap --seed challenges/seeds.jsonl
python tools/proof_loop.py gap --attempts 1
```

The first candidate adds an assumption, so the compiler rejects it. The second uses a lemma and Lean verifies the proof. Running again checks the accepted proof against the same goal.

```text
1: rejected
2: verified
1: verified
```

## Connect a model

Pass a trusted executable as the final option. The adapter receives one JSON object on standard input and returns plain proof steps on standard output. First test with the deterministic local adapter.

```sh
python tools/proof_loop.py gap --out target/demo --attempts 2 --model python tools/mock_adapter.py
```

For a local Ollama installation replace YOUR_MODEL with an installed model. The following exercise has a different goal and no guaranteed solution from the generator.

```sh
python tools/proof_loop.py challenges/community/doppler/goal.phy --attempts 4 --out target/doppler --model ollama run YOUR_MODEL
```

## Adapter protocol

| Input field | Contents |
|---|---|
| `instruction` | Allowed proof syntax and output format |
| `statement` | The fixed problem text |
| `attempts` | Prior candidates and diagnostics in this run |
| `examples` | Up to three recent accepted examples from the output directory |

For the gap challenge, a valid response is the following text with no Markdown fences.

[challenges/solutions/gap.phy](https://github.com/PAMF2/kinetheorix/blob/main/challenges/solutions/gap.phy)

```phy
use lowerBound vacuum first bound by linarith
finish by linarith
```

## Reuse verified results

The default output directory is `target/proof-loop`. The file `attempts.jsonl` records a statement hash, proof, diagnostics, emitted Lean when available, toolchain and verdict. A successful attempt writes separate .phy and .lean files.

The loop ranks previous successes for the same statement hash and verifies them again. Without a model it falls back to a bounded tactic search. Use `--attempts` from 1 to 20. This is retrieval and replay without weight updates.

> Keep sensitive work in separate output directories. An adapter may transmit the statement, earlier examples and diagnostics to an external provider. Only run adapters you trust.
