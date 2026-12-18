//! Export each state or parameter as a PhysLean dimension plus two SI axes.
use crate::{Dim, dynamics::Model};

fn export_one(name: &str, dim: Dim) -> String {
    let [m, l, t, i, k, n, j] = dim;
    format!(
        "def si_{name} : SI := ({m}, {l}, {t}, {i}, {k}, {n}, {j})
def phys_{name} : Dimension × ℚ × ℚ := toPhys si_{name}
theorem roundtrip_{name} : fromPhys phys_{name} = si_{name} :=
  siRoundtrip si_{name}
#print axioms roundtrip_{name}

"
    )
}

pub fn export(m: &Model) -> String {
    let mut out = "import PhysicsLib.Units\nopen Kinetheorix\nnamespace KtxExport\n\n".to_string();
    for name in &m.inputs {
        out.push_str(&export_one(&format!("input_{name}"), m.vars[name].0))
    }
    out.push_str(&export_one("result", m.invariant.dim));
    out.push_str("end KtxExport\n");
    out
}
