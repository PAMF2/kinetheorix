# Analyze measurements

Estimate gravity from a pendulum, then generate an experiment from CSV.

## Measure a pendulum

Measure the elapsed seconds for several complete small swings. Use the pivot-to-center length in meters. To try the workflow first, save these **synthetic** observations as `swings.csv`.

```csv
length,elapsed,cycles
1,20.06,10
1,20.05,10
1,20.07,10
```

[examples/pendulum.phy](https://github.com/PAMF2/kinetheorix/blob/main/examples/pendulum.phy)

```phy
# One measurement per row, SI units. Use small swings.
input length = m
input elapsed = s
input cycles = 1
positive length
positive elapsed
count cycles
let period = elapsed/cycles
let pi = 3.141592653589793
measure 4*pi^2*length/period^2
reference 9.80665*m/s^2
```

```sh
cargo run -- experiment examples/pendulum.phy swings.csv
```

The model divides elapsed time by the cycle count and estimates gravitational acceleration from the small-angle formula. Expect about 9.81 m/s². A spread across repeated trials does not capture systematic timing or length errors.

## Read the data contract

Use a simple comma-separated file with one header row and numeric inputs. Match names exactly. `positive` rejects nonpositive values and `count` requires a positive integer with dimension one. Each row must have the same number of columns. Use `-` instead of the filename to read standard input.

## Generate a model from CSV

The historical Morley dataset stores the speed in km/s minus 299000. Declare the stored residual as a number and restore the scale explicitly. Pick an unused output filename.

```sh
cargo build --locked --release
python tools/from_csv.py data/morley.csv target/light.phy --unit Speed=1 --measure "(Speed+299000)*1000*m/s"
cargo run -- experiment target/light.phy data/morley.csv
```

The generator evaluates the experiment before writing the file. Repeat `--unit` for each selected column. Expect 100 observations and a mean near 299,852,400 m/s.

## Compare expansion rates

```sh
cargo run -- experiment challenges/hubble.phy challenges/hubble.csv
```

The historical estimates 73.04 ± 1.04 and 67.4 ± 0.5 use km/s/Mpc. The difference divided by the quadrature sum of their uncertainties gives 4.888 assuming independence. [Read the sources and research question](challenges.html#hubble).
