"""Run every kaggle-task oracle through its harness probes.

Usage: python tools/check_kaggle_oracles.py
Exit 0 only if all 30 oracles behave as specified
(pass-tasks succeed, break-tasks fail as specified).
"""

import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools"))

from make_kaggle_tasks import OUT, TASKS, _probes  # noqa: E402


def main() -> int:
    env = dict(os.environ)
    elan = os.path.expanduser("~/.elan/bin")
    if os.path.isdir(elan):
        env["PATH"] = elan + os.pathsep + env.get("PATH", "")
    failures = []
    for t in TASKS:
        for sub, rest, must_pass in _probes(t):
            cmd = ["cargo", "run", "--", sub,
                   os.path.join(ROOT, t["source"])] + rest.split()
            try:
                r = subprocess.run(cmd, cwd=ROOT, env=env, capture_output=True,
                                   text=True, encoding="utf-8",
                                   errors="replace", timeout=600)
            except subprocess.TimeoutExpired:
                failures.append((t["slug"], sub, "timeout"))
                continue
            ok = (r.returncode == 0)
            if ok != must_pass:
                failures.append((t["slug"], sub,
                                 f"exit={r.returncode} expected "
                                 f"{'pass' if must_pass else 'fail'}"))
                tail = (r.stderr or r.stdout or "")[-500:]
                print(f"--- {t['slug']} {sub} ---\n{tail}")
    print(f"{len(TASKS) - len({s for s, _, _ in failures})}/{len(TASKS)} task oracles green")
    for slug, sub, why in failures:
        print(f"FAIL {slug} [{sub}]: {why}")
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(main())
