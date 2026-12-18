"""Reproducible end-to-end benchmarks. Only Python's standard library is needed."""
import argparse
import csv
import json
import math
import os
from pathlib import Path
import platform
import re
import statistics
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
BIN = ROOT / "target" / "release" / ("kinetheorix.exe" if os.name == "nt" else "kinetheorix")


def require(ok, message):
    if not ok:
        raise RuntimeError(message)


def run(*args, failure=None):
    start = time.perf_counter_ns()
    proc = subprocess.run([BIN, *args], cwd=ROOT, capture_output=True, encoding="utf-8", timeout=300)
    elapsed = (time.perf_counter_ns() - start) / 1e6
    output = proc.stdout + proc.stderr
    if failure:
        require(proc.returncode == 1 and failure in output and "Verified by Lean 4" not in output,
                f"{args} expected controlled rejection ({failure}): {output}")
    else:
        require(proc.returncode == 0, f"{args}: {output}")
    return proc.stdout, elapsed


def dimensions(folder):
    # Independent SI expansions, paired with single-exponent mutations.
    units = dict(Hz="1/s", N="kg*m/s^2", Pa="kg/m/s^2", J="kg*m^2/s^2",
                 W="kg*m^2/s^3", C="A*s", V="kg*m^2/s^3/A", ohm="kg*m^2/s^3/A^2",
                 T="kg/s^2/A", F="A^2*s^4/kg/m^2")
    path = folder / "case.phy"
    pairs = 0
    for unit, expanded in units.items():
        for base in "kg m s A K mol cd".split():
            for n in range(1, 6):
                for mutation in (0, 1):
                    program = f"let result = {unit}*{base}^{n} + ({expanded})*{base}^{n+mutation}\n"
                    path.write_text(program, encoding="utf-8")
                    try:
                        run("check", path, failure="incompatible dimensions" if mutation else None)
                    except RuntimeError as error:
                        raise RuntimeError(program) from error
                pairs += 1
    return {"valid_accepted": pairs, "mutants_rejected": pairs}


def numerical(folder):
    results = []
    for steps in [10, 20, 40, 80, 160]:
        scenario = folder / "step.txt"
        scenario.write_text(f"set mass=2*kg\nset omega=1*Hz\nset x=1*m\nset v=0*m/s\n"
                            f"step {1/steps}*s\nsteps {steps}\n", encoding="utf-8")
        out, _ = run("simulate", "examples/spring.phy", scenario)
        rows = list(csv.reader(out.splitlines()))[1:]
        require(len(rows) == steps+1, "wrong sample count")
        errors = []
        for i, row in enumerate(rows):
            t, x, v, energy, change = map(float, row)
            require(abs(t - i/steps) < 1e-12, "wrong time grid")
            require(math.isfinite(change) and abs(energy-1-change) < 1e-12, "wrong energy")
            errors.append((abs(x-math.cos(t)), abs(v+math.sin(t)), abs(change)))
        peaks = list(map(max, zip(*errors)))
        require(all(math.isfinite(x) for x in peaks), "non-finite result")
        entry = dict(steps=steps, max_position_error_m=peaks[0],
                     max_velocity_error_m_s=peaks[1], max_energy_drift_J=peaks[2])
        if results:
            order = math.log2(results[-1]["max_position_error_m"] / peaks[0])
            require(3.75 < order < 4.25, f"unexpected RK4 convergence order {order}")
            entry["position_order"] = order
        results.append(entry)
    require(results[-1]["max_position_error_m"] < 2e-11, "position error too high")
    return results


def measurements():
    with (ROOT / "data/morley.csv").open(encoding="utf-8") as file:
        speeds = [(int(row["Speed"])+299000)*1000 for row in csv.DictReader(file)]
    out, _ = run("experiment", "examples/michelson.phy", "data/morley.csv")
    stats = {line.split()[0]: float(line.split()[2]) for line in out.splitlines()}
    require(len(speeds) == stats["observations"] == 100, "missing measurements")
    require(abs(stats["mean"]-statistics.mean(speeds)) < 1e-5, "wrong mean")
    require(abs(stats["sample_sd"]-statistics.stdev(speeds)) < 1e-5, "wrong sample SD")
    return stats


def latency():
    cases = {"check": ["check", "examples/spring.phy"],
             "derive": ["derive", "examples/lagrange.phy"],
             "simulate_1000": ["simulate", "examples/spring.phy", "scenarios/spring.txt"],
             "experiment_100": ["experiment", "examples/michelson.phy", "data/morley.csv"],
             "emit_lean": ["lean", "examples/total_energy.phy"]}
    report = {}
    for name, args in cases.items():
        run(*args)
        times = sorted(run(*args)[1] for _ in range(21))
        report[name] = {"median_ms": statistics.median(times), "p95_ms": times[19]}
    return report


def wave_ring():
    output, _ = run("simulate", "examples/wave_ring.phy", "scenarios/wave_ring.txt")
    rows = list(csv.reader(output.splitlines()))[1:]
    require(len(rows) == 1001, "incomplete wave trajectory")
    position = energy = 0.0
    for i, row in enumerate(rows):
        t = i / 100
        require(abs(float(row[0]) - t) < 1e-10, "wave time grid")
        amplitude = math.cos(math.sqrt(2) * t)
        for value, target in zip(row[1:9:2], [amplitude, 0, -amplitude, 0], strict=True):
            error = abs(float(value) - target)
            require(error < 1e-8, f"wave displacement at {t}")
            position = max(position, error)
        drift = abs(float(row[-2]) - 2)
        require(drift < 1e-9, f"wave energy at {t}")
        energy = max(energy, drift)
    return dict(max_position_error_m=position, max_energy_error_J=energy)


def rotation():
    output, _ = run("simulate", "examples/noether_rotation.phy", "scenarios/noether.txt")
    rows = list(csv.reader(output.splitlines()))[1:]
    require(len(rows) == 1001, "incomplete rotation trajectory")
    errors = [abs(float(row[-2]) - 2.0) for row in rows]
    require(all(error < 1e-9 for error in errors), "angular momentum drift")
    run("derive", "benchmarks/broken_rotation.phy", failure="broken symmetry: delta L")
    return dict(steps=len(rows)-1, max_absolute_error=max(errors), broken_symmetry_rejected=True)


def audit(path, prefix, count):
    output = subprocess.check_output(["lake", "env", "lean", path], cwd=ROOT,
                                     encoding="utf-8", timeout=300)
    names = []
    for name, axioms in re.findall(r"'([^']+)' depends on axioms: \[(.*?)\]", output):
        require(name.startswith(prefix) and set(axioms.split(", ")) <=
                {"propext", "Classical.choice", "Quot.sound"}, output)
        names.append(name)
    require(len(set(names)) == count, output)
    return names


def current_slope():
    output, _ = run("simulate", "examples/fput_current.phy", "scenarios/fput.txt")
    rows = list(csv.reader(output.splitlines()))[1:]
    require(len(rows) == 11, "incomplete current trajectory")
    j0, j1, j2 = [float(row[-2]) for row in rows[:3]]
    h = float(rows[1][0])
    require(h == 0.0001 and float(rows[2][0]) == 2*h and j0 == -1, "unexpected current data")
    slope = (-3*j0 + 4*j1 - j2)/(2*h)
    require(abs(slope - 1.5) < 1e-6, "wrong FPUT current slope")
    return dict(initial_W=j0, slope_W_per_s=slope, exact_W_per_s=1.5)


def proofs():
    results = {}
    artifacts = ROOT / "target" / "lean-sources"
    artifacts.mkdir(exist_ok=True)
    subprocess.run(["lake", "build", "PhysicsLib"], cwd=ROOT, check=True, timeout=900)
    results["library"] = audit("PhysicsLib.lean", "Kinetheorix.", 9)
    for problem in ("gap", "asymmetry", "recoil"):
        solution = f"challenges/solutions/{problem}.phy"
        lean, _ = run("challenge", problem, solution, "--lean")
        output, ms = run("challenge", problem, solution)
        require("Verified by Lean 4" in output, output)
        (artifacts / f"challenge_{problem}.lean").write_text(lean, encoding="utf-8")
        results[f"challenge_{problem}"] = dict(accepted=True, elapsed_ms=ms)
    dimensions_file = artifacts / "Dimensions.lean"
    source, _ = run("physlean", "examples/noether_rotation.phy")
    dimensions_file.write_text(source, encoding="utf-8")
    results["dimensions"] = audit(dimensions_file, "KtxExport.", 7)
    for name in ("work impulse boost gravity_energy angular quantum oscillator spring lagrange "
                 "mechanics pendulum_theory total_energy coupled_energy noether_translation "
                 "noether_rotation precession rotating_tensor wave_ring fput_current fput_witness").split():
        path = f"examples/{name}.phy"
        source, _ = run("lean", path)
        names = [line.split()[-1] for line in source.splitlines() if line.startswith("#print axioms ")]
        expected = 2 if name in ("mechanics", "total_energy") else 1
        require(len(set(names)) == expected, f"unexpected theorem count in {name}")
        output, ms = run("prove", path)
        require("Verified by Lean 4" in output and "sorryAx" not in output, output)
        (artifacts / f"{name}.lean").write_text(source, encoding="utf-8")
        results[name] = dict(verified=names, elapsed_ms=ms)
    for name, diagnostic in [("examples/false.phy", "error: `grind` failed"), ("examples/wrong_energy.phy", "unsolved goals"),
                             ("benchmarks/false_step.phy", "unsolved goals"),
                             ("benchmarks/wrong_balance.phy", "made no progress")]:
        run("lean", name)
        _, ms = run("prove", name, failure=diagnostic)
        results[name] = dict(rejected=True, elapsed_ms=ms)
    return results


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--proofs", action="store_true", help="run the Lean suite instead")
    args = parser.parse_args()
    subprocess.run(["cargo", "build", "--locked", "--release"], cwd=ROOT, check=True)
    report = {"os": platform.system(), "arch": platform.machine(),
              "rustc": subprocess.check_output(["rustc", "--version"], text=True).strip()}
    if args.proofs:
        report["proofs"] = proofs()
    else:
        with tempfile.TemporaryDirectory() as folder:
            report["dimensions"] = dimensions(Path(folder))
            report["rk4"] = numerical(Path(folder))
        hubble, _ = run("experiment", "challenges/hubble.phy", "challenges/hubble.csv")
        require("mean = 4.887561225 " in hubble, hubble)
        report["historical_hubble_z"] = float(hubble.splitlines()[1].split()[2])
        report["michelson"] = measurements()
        report["rotation"] = rotation()
        report["wave_ring"] = wave_ring()
        report["fput"] = current_slope()
        report["cli"] = latency()
    file = ROOT / "target" / ("proofs.json" if args.proofs else "benchmarks.json")
    file.write_text(json.dumps(report, indent=2)+"\n", encoding="utf-8")
    print(file.read_text(encoding="utf-8"))


if __name__ == "__main__":
    main()
