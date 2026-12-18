"""Turn selected CSV columns into a checked Kinetheorix experiment."""
import argparse
import csv
import os
from pathlib import Path
import subprocess
import tempfile

root = Path(__file__).resolve().parents[1]
binary = root / "target/release" / ("kinetheorix.exe" if os.name == "nt" else "kinetheorix")
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("csv", type=Path)
parser.add_argument("output", type=Path)
parser.add_argument("--unit", action="append", required=True, metavar="COLUMN=UNIT")
parser.add_argument("--measure", required=True)
args = parser.parse_args()
with args.csv.open(encoding="utf-8-sig", newline="") as stream:
    header = next(csv.reader(stream), [])
lines = []
for spec in args.unit:
    column, sep, unit = spec.partition("=")
    if not sep or header.count(column) != 1 or not column.isascii() or not column.isidentifier():
        parser.error(f"Expected a unique identifier in the CSV header: {column}")
    lines.append(f"input {column} = {unit}")
lines.append(f"measure {args.measure}")
if any(len(line.splitlines()) != 1 or "\n" in line or "\r" in line or "#" in line for line in lines):
    parser.error("Use single-line expressions without comments")
source = "\n".join(lines) + "\n"
with tempfile.TemporaryDirectory() as tmp:
    model = Path(tmp) / "experiment.phy"
    model.write_bytes(source.encode())
    subprocess.run([binary, "experiment", model, args.csv], check=True)
with args.output.open("x", encoding="utf-8") as dest:
    dest.write(source)
