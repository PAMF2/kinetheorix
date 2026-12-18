"""Deterministic offline model stand-in for the proof feedback integration test."""
import json
import sys

request = json.load(sys.stdin)
assert "goal first-vacuum" in request["statement"]
if not request["attempts"]:
    print("assume 1 == 0")
else:
    assert "expected have, use or finish" in request["attempts"][-1]["diagnostic"]
    print("use lowerBound vacuum first bound by linarith")
    print("finish by linarith")
