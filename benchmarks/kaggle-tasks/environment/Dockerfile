# Eval image for kinetheorix Kaggle tasks.
# Rust builds the CLI; Elan provides the pinned Lean toolchain for `prove`.
FROM rust:1.88-bookworm

RUN apt-get update && apt-get install -y --no-install-recommends curl git \
  && rm -rf /var/lib/apt/lists/*

# Elan + pinned toolchain (version lives in lean-toolchain).
ENV ELAN_HOME=/opt/elan PATH=/opt/elan/bin:$PATH
RUN curl https://elan.lean-lang.org/elan-init.sh -sSf | sh -s -- -y --no-modify-path

WORKDIR /repo
COPY . /repo
RUN elan toolchain install "$(cat lean-toolchain | tr -d ' \r\n')" \
  && lake exe cache get \
  && lake build PhysicsLib \
  && cargo build --locked --release

# Usage (inside the image):
#   sh benchmarks/kaggle-tasks/run.sh <slug> <solution.phy>
