pub type Dim = [i32; 7];
pub const BASE: [&str; 7] = ["kg", "m", "s", "A", "K", "mol", "cd"];
pub const DERIVED: &[(&str, Dim)] = &[
    ("Hz", [0, 0, -1, 0, 0, 0, 0]),
    ("N", [1, 1, -2, 0, 0, 0, 0]),
    ("Pa", [1, -1, -2, 0, 0, 0, 0]),
    ("J", [1, 2, -2, 0, 0, 0, 0]),
    ("W", [1, 2, -3, 0, 0, 0, 0]),
    ("C", [0, 0, 1, 1, 0, 0, 0]),
    ("V", [1, 2, -3, -1, 0, 0, 0]),
    ("ohm", [1, 2, -3, -2, 0, 0, 0]),
    ("T", [1, 0, -2, -1, 0, 0, 0]),
    ("F", [-1, -2, 4, 2, 0, 0, 0]),
];

pub fn format_dim(d: Dim) -> String {
    let units = BASE
        .iter()
        .zip(d)
        .filter(|(_, n)| *n != 0)
        .map(|(u, n)| {
            if n == 1 {
                u.to_string()
            } else {
                format!("{u}^{n}")
            }
        })
        .collect::<Vec<_>>();
    if units.is_empty() {
        "1".into()
    } else {
        units.join(" ")
    }
}
