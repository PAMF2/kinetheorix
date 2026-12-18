const catalog = [
  {
    "id": "fput",
    "title": "How does heat conduction scale in a nonlinear chain?",
    "field": "Statistical mechanics",
    "description": "In a symmetric FPUT-\u03b2 chain at zero pressure, does thermal conductivity grow as the chain length raised to 2/5 at fixed positive temperature?",
    "criteria": "Fix the boundary reservoirs, the linear response limit and the order of the large-system limits. Establish or refute the asymptotic exponent with controlled errors. A local balance and the four-site result below do not determine long-time correlations or this exponent.",
    "links": [
      [
        "Lepri, Livi and Politi \u00b7 transport review",
        "https://arxiv.org/abs/2602.15512"
      ],
      [
        "Journal version and open questions",
        "https://link.springer.com/article/10.1007/s10955-026-03692-1"
      ]
    ],
    "kind": "Theory",
    "author": "Kinetheorix",
    "status": "Research"
  },
  {
    "id": "pyrochlore",
    "title": "Which symmetries survive in a frustrated quantum magnet?",
    "field": "Condensed matter",
    "description": "For the nearest-neighbor spin-\u00bd Heisenberg antiferromagnet on the three-dimensional pyrochlore lattice, is there long-range valence-bond order in the thermodynamic ground state?",
    "criteria": "Specify a bond-order observable that separates the proposed crystal pattern from competing spin-liquid states. Bound the thermodynamic limit using compatible boundary conditions. A comparison of variational energies on a few clusters is not conclusive.",
    "links": [
      [
        "Spin-liquid proposal",
        "https://arxiv.org/abs/2311.11561"
      ],
      [
        "Valence-bond crystal proposal",
        "https://arxiv.org/abs/2509.13746"
      ]
    ],
    "kind": "Theory",
    "author": "Kinetheorix",
    "status": "Research"
  },
  {
    "id": "evaporation",
    "title": "How could Hawking radiation return quantum information?",
    "field": "Quantum gravity",
    "description": "For an evaporating black hole formed from a pure state in asymptotically flat spacetime, what dynamics would recover the initial quantum information in the outgoing radiation?",
    "criteria": "State the gravitational model and accessible observables. Construct a recovery map for a specified family of initial states and bound the error. Distinguish an analogue horizon, an entropy calculation and a microscopic recovery mechanism in gravity.",
    "links": [
      [
        "Semiclassical assumptions and singularities",
        "https://arxiv.org/abs/2305.01617"
      ],
      [
        "Information recovery in an analogue model",
        "https://arxiv.org/abs/2602.07043"
      ]
    ],
    "kind": "Theory",
    "author": "Kinetheorix",
    "status": "Research"
  },
  {
    "id": "spin-two",
    "title": "Does the spin-2 chain stay gapped?",
    "field": "Condensed matter",
    "description": "For the periodic spin-2 antiferromagnetic Heisenberg chain, does a strictly positive lower bound separate the ground eigenspace from the next distinct energy for all sufficiently large even lengths?",
    "criteria": "Prove SpinTwo.uniformGap or its negation. First check the ladder coefficients on a two-site basis and compare small spectra with exact diagonalization. The cited spin-1 result treats a different Hamiltonian.",
    "kind": "Theory",
    "author": "Kinetheorix",
    "links": [
      [
        "Spin-1 result",
        "https://arxiv.org/abs/2611.11049"
      ],
      [
        "Numerical context",
        "https://arxiv.org/abs/1909.02178"
      ]
    ],
    "status": "Research"
  },
  {
    "id": "flow",
    "title": "Can an unforced periodic flow break down?",
    "field": "Fluid dynamics",
    "description": "For every positive viscosity and smooth divergence-free velocity on the three-torus, does a smooth global solution exist with zero forcing?",
    "criteria": "Prove unforcedGlobal or its negation. Check the formal boundary conditions against Fefferman B. The OpenAI breakdown examples use external forcing in C and D. Start with a shear flow beyond constantFlow.",
    "kind": "Theory",
    "author": "Kinetheorix",
    "links": [
      [
        "Fefferman, alternative B",
        "https://www.claymath.org/wp-content/uploads/2022/06/navierstokes.pdf"
      ],
      [
        "Forced breakdown",
        "https://github.com/openai/NavierStokesAndEuler"
      ]
    ],
    "status": "Research"
  },
  {
    "id": "mass-gap",
    "title": "Where does the first excitation begin?",
    "field": "Quantum theory",
    "description": "Can a nontrivial four-dimensional quantum Yang\u2013Mills construction for each compact simple gauge group exclude all spectrum in an interval (0, \u03b4) above the vacuum, with \u03b4 positive?",
    "criteria": "Identify the physical Hamiltonian, its vacuum sector and spectrum. Derive a lower bound that survives the volume and continuum limits. The library supplies only gap and gap_iff. The existence proof explicitly leaves the mass gap out.",
    "kind": "Theory",
    "author": "Kinetheorix",
    "links": [
      [
        "Jaffe and Witten",
        "https://www.claymath.org/wp-content/uploads/2022/06/yangmills.pdf"
      ],
      [
        "Existence and matching",
        "https://github.com/yang-mills-group/OpenAI-YM-20261104"
      ]
    ],
    "status": "Research"
  },
  {
    "id": "hubble",
    "title": "Why do expansion rates disagree?",
    "field": "Cosmology",
    "description": "Can a calibration shift or a change to the cosmological model reconcile distance-ladder and early-universe estimates without degrading independent predictions?",
    "criteria": "Reproduce the historical Planck and SH0ES comparison. Then propagate covariance and test a proposed explanation on independent data. The one-row example assumes independent Gaussian errors and uses rounded estimates in km/s/Mpc. It is not a current combined inference.",
    "kind": "Experiment",
    "author": "Kinetheorix",
    "links": [
      [
        "Planck 2018",
        "https://arxiv.org/abs/1807.06209"
      ],
      [
        "SH0ES",
        "https://arxiv.org/abs/2112.04510"
      ]
    ],
    "status": "Research"
  },
  {
    "id": "matter",
    "title": "Why is there more matter than antimatter?",
    "field": "Particle physics",
    "description": "Which early-universe mechanism can account for the observed excess of baryons over antibaryons?",
    "criteria": "Specify a rate model and initial conditions. Derive a relic abundance, compare with an independent estimate and identify a falsifiable laboratory prediction. Begin by checking cancellation in the symmetric limit.",
    "kind": "Experiment",
    "author": "Kinetheorix",
    "links": [
      [
        "CERN",
        "https://home.cern/science/physics/antimatter/"
      ]
    ],
    "status": "Research"
  },
  {
    "id": "dark-matter",
    "title": "What could produce a xenon recoil signal?",
    "field": "Particle physics",
    "description": "Which dark matter scattering models remain compatible with the measured xenon recoil spectrum and known backgrounds?",
    "criteria": "Fix a candidate mass, target response and halo assumptions. Reproduce one published exclusion point with documented uncertainties before varying the model. A bound on one candidate cannot identify all dark matter.",
    "kind": "Experiment",
    "author": "Kinetheorix",
    "links": [
      [
        "LZ collaboration",
        "https://lz.lbl.gov/"
      ]
    ],
    "status": "Research"
  },
  {
    "id": "gap",
    "title": "From a bound to separation",
    "field": "Quantum theory",
    "description": "Apply a conditional lemma to compare two energy levels. The bound is an assumption.",
    "path": "challenges/gap.phy",
    "author": "PAMF2",
    "solutions": [
      "challenges/solutions/gap.phy"
    ],
    "kind": "Practice",
    "source": "theorem lowerBound\nsymbol ground = J\nsymbol excited = J\nsymbol delta = J\nassume delta > 0*J\nassume excited >= ground+delta\nprove excited > ground by linarith\nend\n\ntheorem separated\nsymbol vacuum = J\nsymbol first = J\nsymbol bound = J\nassume bound > 0*J\nassume first-vacuum >= bound\ngoal first-vacuum > 0*J",
    "status": "Solved"
  },
  {
    "id": "asymmetry",
    "title": "Count particles and antiparticles",
    "field": "Particle physics",
    "description": "Recover a product from the total population and excess. This identity is independent of any baryogenesis mechanism.",
    "path": "challenges/asymmetry.phy",
    "author": "PAMF2",
    "solutions": [
      "challenges/solutions/asymmetry.phy"
    ],
    "kind": "Practice",
    "source": "theorem normalized\nsymbol matter = 1\nsymbol anti = 1\nsymbol total = 1\nsymbol excess = 1\nassume total == matter+anti\nassume excess == matter-anti\ngoal total^2-excess^2 == 4*matter*anti",
    "status": "Solved"
  },
  {
    "id": "recoil",
    "title": "Elastic recoil limit",
    "field": "Particle physics",
    "description": "Bound the numerator of the maximum energy transfer fraction for elastic scattering.",
    "path": "challenges/recoil.phy",
    "author": "PAMF2",
    "solutions": [
      "challenges/solutions/recoil.phy"
    ],
    "kind": "Practice",
    "source": "theorem elasticBound\nsymbol target = kg\nsymbol particle = kg\ngoal 4*particle*target <= (particle+target)^2",
    "status": "Solved"
  },
  {
    "title": "Two bodies, two frames",
    "field": "Mechanics",
    "author": "PAMF2",
    "description": "Split the kinetic energy of two equal masses into center-of-mass and relative motion. This identity uses four times the physical energy.",
    "id": "collision",
    "kind": "Practice",
    "path": "challenges/community/collision/goal.phy",
    "solutions": [
      "challenges/community/collision/solutions/PAMF2.phy"
    ],
    "source": "theorem kineticSplit\nsymbol mass = kg\nsymbol u = m/s\nsymbol v = m/s\ngoal 2*mass*(u^2+v^2) == mass*(u+v)^2+mass*(u-v)^2",
    "status": "Solved"
  },
  {
    "title": "An approaching source",
    "field": "Waves",
    "author": "PAMF2",
    "description": "Show that a subsonic source moving toward a stationary listener raises the observed frequency. The product relation assumes a stationary medium.",
    "id": "doppler",
    "kind": "Practice",
    "path": "challenges/community/doppler/goal.phy",
    "solutions": [],
    "source": "theorem dopplerRatio\nsymbol frequency = Hz\nsymbol seen = Hz\nsymbol waveSpeed = m/s\nsymbol approach = m/s\nassume frequency > 0*Hz\nassume approach > 0*m*Hz\nassume waveSpeed > approach\nassume seen*(waveSpeed-approach) == frequency*waveSpeed\ngoal seen > frequency",
    "status": "Unsolved exercise"
  }
];
