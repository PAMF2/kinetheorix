"""Generate proof steps, replay successful attempts and record Lean diagnostics."""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import os
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
BIN = ROOT / "target/release" / ("kinetheorix.exe" if os.name == "nt" else "kinetheorix")
TASK = """Return only proof steps, without Markdown. The statement is fixed.
Use zero or more 'have EXPR == EXPR by TACTIC' or 'use LEMMA SYMBOLS by TACTIC'
lines, then 'finish by TACTIC'. Available tactics: ring, linarith, nlinarith,
grind, positivity. Use 0*unit for dimensioned zero. Correct previous errors."""


def call(argv, stdin=None):
    return subprocess.run(argv, input=stdin, capture_output=True, encoding="utf-8",
                          timeout=240, cwd=ROOT)


def records(path):
    if path.exists():
        with path.open(encoding="utf-8") as stream:
            for line in stream:
                yield json.loads(line)


def attempt(problem, candidate):
    if not isinstance(candidate, str) or len(candidate.encode()) > 16384:
        raise ValueError("Expected at most 16 KiB of proof text")
    with tempfile.TemporaryDirectory() as tmp:
        proof = Path(tmp) / "candidate.phy"
        proof.write_bytes(candidate.encode())
        args = [BIN, "challenge", problem, proof]
        emitted = call([*args, "--lean"])
        if emitted.returncode:
            return False, emitted.stderr, ""
        checked = call(args)
        report = checked.stdout + checked.stderr
        ok = checked.returncode == 0 and "Verified by Lean 4" in checked.stdout
        return ok, report, emitted.stdout


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("problem", help="built-in ID or path to a .phy goal")
    parser.add_argument("--attempts", type=int, default=5, choices=range(1, 21))
    parser.add_argument("--seed", type=Path, help="JSONL records with a proof field")
    parser.add_argument("--out", type=Path, default=ROOT / "target/proof-loop")
    parser.add_argument("--model", nargs=argparse.REMAINDER,
                        help="trusted command receiving a JSON prompt on stdin, must come last")
    args = parser.parse_args()
    if args.problem.endswith(".phy"):
        args.problem = str(Path(args.problem).resolve())
    goal = call([BIN, "challenge", args.problem])
    goal.check_returncode()
    digest = hashlib.sha256(goal.stdout.encode()).hexdigest()
    args.out.mkdir(parents=True, exist_ok=True)
    history = args.out / "attempts.jsonl"
    successes = [r for r in records(history) if r["accepted"]]
    rank = Counter(r["proof"] for r in successes if r["goal_hash"] == digest)
    queue = [r["proof"] for r in records(args.seed)] if args.seed else []
    queue.extend(p for p, _ in rank.most_common())
    if not args.model:
        queue.extend("finish by " + t for t in ("linarith", "ring", "nlinarith", "grind", "positivity"))
    previous = []
    for i in range(args.attempts):
        if queue:
            proof = queue.pop(0)
        elif args.model:
            prompt = dict(instruction=TASK, statement=goal.stdout, attempts=previous,
                          examples=[dict(statement=r["statement"], proof=r["proof"]) for r in successes[-3:]])
            generated = call(args.model, json.dumps(prompt))
            generated.check_returncode()
            proof = generated.stdout.strip()
        else:
            break
        accepted, report, lean = attempt(args.problem, proof)
        result = dict(statement=goal.stdout, goal_hash=digest, proof=proof,
                      accepted=accepted, diagnostic=report[-4096:], lean=lean,
                      toolchain=(ROOT / "lean-toolchain").read_text().strip())
        with history.open("a", encoding="utf-8") as stream:
            stream.write(json.dumps(result) + "\n")
        previous.append(dict(proof=proof, diagnostic=result["diagnostic"]))
        print(f"{i+1}: {'verified' if accepted else 'rejected'}", flush=True)
        if accepted:
            for ext, text in [("phy", proof), ("lean", lean)]:
                (args.out / f"Proof_{digest}.{ext}").write_bytes(text.encode())
            return
    raise SystemExit("No verified solution within the attempt budget")


if __name__ == "__main__":
    main()
