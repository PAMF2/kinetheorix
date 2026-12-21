# Partnership form — suggested answers (Kinetheorix)

Status: DRAFT. Fields marked [FILL] need the applicant's personal/org data.
Everything else is grounded in the repo at commit `20104fe` (30/30 oracles green).

## Identity (applicant fills)

- First name: [FILL]
- Last name: [FILL]
- Email / confirm: [FILL]
- Title/Role: [FILL — e.g. Independent researcher / Founder]
- Organization name: [FILL — or Independent, if no company]
- Organization website: https://github.com/PAMF2/kinetheorix
- Organization type: Other (independent open-source project, MIT-licensed).
  If filing as a company, switch to For-profit company / startup.

## Expertise links

- Repo: https://github.com/PAMF2/kinetheorix (commit `20104fe`)
- Task package: `benchmarks/kaggle-tasks/` — 30 tasks, each with
  `instruction.md`, generated `tests.sh`, `task.json`; shared `run.sh`
  and `environment/Dockerfile`
- Proposal: `docs/kaggle-fund-proposal.md`
- Verifiers: SI dimensional analysis (700 generated cases), RK4 solver
  with enforced convergence orders, Lean 4 + Mathlib proofs with axiom
  allowlist, 100-row historical Michelson comparison

## Exclusivity & rights (answer honestly)

- Platform exclusivity: **Open to discussing exclusivity**. The task
  package is MIT-licensed on public GitHub today, so strict exclusivity
  would need a carved-out private split — willing to discuss.
- Exclusivity scope: happy to keep the public sample open and develop a
  private parametric holdout exclusively for Kaggle scoring; underlying
  `.phy` language and tooling stay MIT.
- Funding exclusivity / IP / training rights to another party: **No**.
- Prior exposure: **Yes** — all 30 current tasks and the v1 holdout
  samples live on public GitHub (that is the point: transparent,
  reproducible verification). No split has been sold, licensed, or shared
  with any model developer. Fresh private holdouts (reserved parametric
  seeds) will be generated post-acceptance and never published.
- Data ownership: **Mixed** — task programs and environments are original
  work (sole owner); measurement data derives from public sources
  (Rdatasets `morley` CC0-style mirror with SHA-256 pinned in
  `data/README.md`; SH0ES/Planck rounded estimates for Hubble).

## Benchmark definition

- Name: **Kinetheorix Physics Benchmark (KPB-30)** — "the Lean for
  physical engineering and science".
- Target capability: **Other** — physically grounded modelling:
  dimensionally correct simulation plus machine-checked proof of
  conservation laws (physical engineering + science crossover).
- Summary (paste): Frontier models write fluent physics that is wrong:
  they hardcode numbers, mix incompatible units, drift numerically, and
  assert false conservation laws. KPB-30 makes each failure mode
  machine-checkable: 10 compute tasks (exact SI values), 8
  simulate-and-conserve tasks (RK4 tolerances to 1e-11), 6 proof tasks
  (Lean 4 + Mathlib, axiom allowlist), 3 measurement tasks (real CSV
  data, holdout rows), 3 break tasks (wrong-energy / broken-symmetry /
  false-step programs the agent must refuse and localize). Oracle
  solutions pass; empty programs fail every check.
- Maturity: **Stage 2 → 3**. Taxonomy, scoring, and sources are defined;
  30 tasks run end to end through `run.sh` with verified oracles (30/30)
  and a 50-test repo suite green — but no frontier model has been
  scored yet. Model shakedown is the first post-acceptance milestone.
- Task count & splits: **30 today (all public samples); target ~200**
  with ~30 public and ~170 private parametric holdouts. Current
  `holdout/` directory ships 3 sample holdout CSVs to prove the
  mechanism; production holdouts use reserved seeds and stay private.
- Harbor format: **Containerized (Docker), not yet Harbor**.
  `environment/Dockerfile` (Rust 1.88 + Elan + warm Mathlib) plus a
  shell harness mirroring the Harbor contract (instruction, oracle/noop,
  hidden checks). Full Harbor packaging is planned with DeepMind
  engineers in Q1.

## Compliance & logistics

- PII/PHI: **No**. Synthetic + historical physics data only.
- Requested budget (suggestion): **USD 60,000** — ~$25k task authoring
  and parametric expansion (to ~200), ~$15k measurement collection and
  fault-localization labelling, ~$20k eval compute (Lean/Mathlib builds)
  and leaderboard upkeep. Adjust to your costs.
- Timeline: **Less than 6 months** (30-task core exists; scale-up and
  Harbor port fit in one half).
- Legal checkboxes: read before ticking; the institution/individual must
  be willing to negotiate a definitive agreement.
- Contact for questions: kaggle-benchmark@google.com.
