//! Exact, bounded polynomials over rational coefficients. Used for
//! explanations and candidate construction, never as proof certificates.
use crate::{
    ast::{Expr, Node},
    dynamics::Model,
    format_dim,
};
use std::collections::BTreeMap;
type Result<T> = std::result::Result<T, String>;
const OVERFLOW: &str = "symbolic expansion exceeded i128";
const LIMIT: &str = "symbolic expansion too large";
#[derive(Clone, Debug)]
struct Poly {
    terms: BTreeMap<Vec<String>, i128>,
    denominator: i128,
}
impl Poly {
    fn constant(n: i128) -> Self {
        let mut terms = BTreeMap::new();
        if n != 0 {
            terms.insert(vec![], n);
        }
        Self {
            terms,
            denominator: 1,
        }
    }
    fn name(s: &str) -> Self {
        Self {
            terms: BTreeMap::from([(vec![s.into()], 1)]),
            denominator: 1,
        }
    }
    fn insert(&mut self, key: Vec<String>, value: i128) -> Result<()> {
        if key.len() > 64 || self.terms.len() > 1024 {
            return Err(LIMIT.into());
        }
        let n = value
            .checked_add(*self.terms.get(&key).unwrap_or(&0))
            .ok_or(OVERFLOW)?;
        if n == 0 {
            self.terms.remove(&key);
        } else {
            self.terms.insert(key, n);
        }
        Ok(())
    }
    fn reduce(mut self) -> Self {
        let mut g = self.denominator.unsigned_abs();
        for v in self.terms.values() {
            let mut r = v.unsigned_abs();
            while r != 0 {
                (g, r) = (r, g % r)
            }
        }
        self.denominator /= g as i128;
        for v in self.terms.values_mut() {
            *v /= g as i128
        }
        self
    }
    fn add(&self, b: &Self, sign: i128) -> Result<Self> {
        let mut out = Self::constant(0);
        out.denominator = self
            .denominator
            .checked_mul(b.denominator)
            .ok_or(OVERFLOW)?;
        for (p, scale) in [(self, b.denominator), (b, sign * self.denominator)] {
            for (k, v) in &p.terms {
                out.insert(k.clone(), v.checked_mul(scale).ok_or(OVERFLOW)?)?
            }
        }
        Ok(out.reduce())
    }
    fn mul(&self, b: &Self) -> Result<Self> {
        if self.terms.len() * b.terms.len() > 16384 {
            return Err(LIMIT.into());
        }
        let mut out = Self::constant(0);
        out.denominator = self
            .denominator
            .checked_mul(b.denominator)
            .ok_or(OVERFLOW)?;
        for (a, x) in &self.terms {
            for (k, y) in &b.terms {
                let mut key = a.clone();
                key.extend_from_slice(k);
                key.sort();
                out.insert(key, x.checked_mul(*y).ok_or(OVERFLOW)?)?;
            }
        }
        Ok(out.reduce())
    }
    fn partial(&self, name: &str) -> Result<Self> {
        let mut out = Self::constant(0);
        out.denominator = self.denominator;
        for (k, v) in &self.terms {
            if let Some(i) = k.iter().position(|s| s == name) {
                let mut key = k.clone();
                key.remove(i);
                let n = k.iter().filter(|x| *x == name).count() as i128;
                out.insert(key, v.checked_mul(n).ok_or(OVERFLOW)?)?;
            }
        }
        Ok(out.reduce())
    }
    fn dt(&self, m: &Model) -> Result<Self> {
        let mut sum = Self::constant(0);
        for (name, rate) in &m.equations {
            let dx = self.partial(name)?;
            if !dx.terms.is_empty() {
                sum = sum.add(&dx.mul(&Self::from_expr(rate)?)?, 1)?
            }
        }
        Ok(sum)
    }
    fn from_expr(e: &Expr) -> Result<Self> {
        use Node::*;
        match &e.node {
            Number(n) => Ok(Self::constant(n.parse().map_err(|_| OVERFLOW)?)),
            Name(name, _) => Ok(Self::name(name)),
            Binary(op, a, b) => {
                let x = Self::from_expr(a)?;
                let y = Self::from_expr(b)?;
                match op {
                    '+' => x.add(&y, 1),
                    '-' => x.add(&y, -1),
                    '*' => x.mul(&y),
                    '/' => {
                        let d = *y.terms.get(&vec![]).ok_or("invalid divisor")?;
                        let mut res = x;
                        res.denominator = res.denominator.checked_mul(d).ok_or(OVERFLOW)?;
                        Ok(res.reduce())
                    }
                    _ => unreachable!(),
                }
            }
            Power(x, n) => {
                let base = Self::from_expr(x)?;
                let mut result = Self::constant(1);
                for _ in 0..*n {
                    result = result.mul(&base)?
                }
                Ok(result)
            }
            Function(..) => Err("expected a polynomial".into()),
        }
    }
    fn show(&self) -> String {
        let mut s = String::new();
        for (key, c) in &self.terms {
            if !s.is_empty() {
                s.push_str(if *c < 0 { " - " } else { " + " })
            } else if *c < 0 {
                s.push('-')
            }
            let mut factors = vec![];
            if c.unsigned_abs() != 1 || key.is_empty() {
                factors.push(c.unsigned_abs().to_string())
            }
            let mut i = 0;
            while i < key.len() {
                let name = &key[i];
                let mut j = i + 1;
                while j < key.len() && key[j] == *name {
                    j += 1
                }
                if j - i == 1 {
                    factors.push(name.clone())
                } else {
                    factors.push(format!("{name}^{}", j - i))
                }
                i = j
            }
            s.push_str(&factors.join("*"))
        }
        if s.is_empty() {
            return "0".into();
        }
        if self.denominator != 1 {
            format!("({s})/{}", self.denominator)
        } else {
            s
        }
    }
}

pub fn derive(m: &Model) -> Result<String> {
    let p = Poly::from_expr(&m.invariant)?;
    let mut out = String::new();
    for (name, _) in &m.equations {
        out.push_str(&format!(
            "partial Q / partial {name} = {}\n",
            p.partial(name)?.show()
        ));
    }
    let mut dim = m.invariant.dim;
    dim[2] = dim[2].checked_sub(1).ok_or("dimension overflow")?;
    let derivative = p.dt(m)?;
    out.push_str(&format!(
        "dQ/dt = {} [{}]\n",
        derivative.show(),
        format_dim(dim)
    ));
    if let Some(rate) = &m.balance {
        let residual = derivative.add(&Poly::from_expr(rate)?, -1)?;
        out.push_str(&format!("balance residual = {}\n", residual.show()));
    }
    Ok(crate::vectors::readable(&out))
}

// Cartesian point symmetries at fixed time, with a common generator parameter.
// Rust constructs the candidate. Lean independently checks its time derivative.
pub fn variation(
    m: &Model,
    pairs: &[(&str, &str)],
    generators: &BTreeMap<String, Expr>,
    certificate: &mut Vec<crate::noether::Component>,
) -> Result<(String, String, crate::Dim)> {
    use std::collections::HashSet;
    let axes: HashSet<_> = pairs.iter().flat_map(|&(q, v)| [q, v]).collect();
    if pairs.is_empty()
        || axes.len() != 2 * pairs.len()
        || axes.len() != m.rates.len()
        || !axes.iter().all(|s| m.rates.contains_key(*s))
    {
        return Err("each state must occur once in a coordinate-velocity pair".into());
    }
    if m.invariant.dim != [1, 2, -2, 0, 0, 0, 0] {
        return Err("Lagrangian must have energy dimensions".into());
    }
    if generators
        .keys()
        .any(|key| !pairs.iter().any(|(q, _)| q == key))
    {
        return Err("symmetry components must refer to coordinates".into());
    }
    let l = Poly::from_expr(&m.invariant)?;
    let mut report = String::new();
    let mut energy = l.mul(&Poly::constant(-1))?;
    let mut charge = Poly::constant(0);
    let mut delta = Poly::constant(0);
    let mut expected = None;
    for &(q, v) in pairs {
        let qdot = &m.equations.iter().find(|(name, _)| name == q).unwrap().1;
        if !matches!(&qdot.node,Node::Name(name,_) if name==v) {
            return Err(format!("expected rate {q} = {v}"));
        }
        let p = l.partial(v)?;
        let force = l.partial(q)?;
        let residual = p.dt(m)?.add(&force, -1)?;
        if !residual.terms.is_empty() {
            return Err(format!(
                "Euler-Lagrange residual: {} for {q}",
                residual.show()
            ));
        }
        if pairs.len() == 1 {
            report.push_str(&format!("p = {}\n", p.show()))
        } else {
            report.push_str(&format!("p[{q}] = {}\n", p.show()))
        }
        energy = energy.add(&p.mul(&Poly::name(v))?, 1)?;
        if !generators.is_empty() {
            let xi = match generators.get(q) {
                Some(g) => Poly::from_expr(g)?,
                None => Poly::constant(0),
            };
            let tree = |p: &Poly| {
                crate::ast::parse(&crate::ast::lex(&p.show()), &m.vars, crate::ast::Mode::Real)
            };
            certificate.push(crate::noether::Component {
                momentum: tree(&p)?,
                force: tree(&force)?,
                generator: tree(&xi)?,
                rate: tree(&xi.dt(m)?)?,
            });
        }
        if let Some(generator) = generators.get(q) {
            let mut dim = m.invariant.dim;
            for (i, d) in dim.iter_mut().enumerate() {
                *d = d
                    .checked_sub(m.vars[v].0[i])
                    .and_then(|x| x.checked_add(generator.dim[i]))
                    .ok_or(OVERFLOW)?;
            }
            if expected.replace(dim).is_some_and(|prev| prev != dim) {
                return Err("incompatible symmetry parameter dimensions".into());
            }
            let xi = Poly::from_expr(generator)?;
            for (_, speed) in pairs {
                if !xi.partial(speed)?.terms.is_empty() {
                    return Err("point generators cannot depend on velocities".into());
                }
            }
            delta = delta
                .add(&force.mul(&xi)?, 1)?
                .add(&p.mul(&xi.dt(m)?)?, 1)?;
            charge = charge.add(&p.mul(&xi)?, 1)?;
        }
    }
    report.push_str("Euler-Lagrange residual = 0\n");
    if let Some(dim) = expected {
        if !delta.terms.is_empty() {
            return Err(format!("broken symmetry: delta L = {}", delta.show()));
        }
        if charge.terms.is_empty() {
            return Err("trivial zero Noether charge".into());
        }
        report.push_str(&format!(
            "delta L = 0\nNoether charge = {}\n",
            charge.show()
        ));
        Ok((report, charge.show(), dim))
    } else {
        report.push_str(&format!("E = {}\n", energy.show()));
        Ok((report, energy.show(), m.invariant.dim))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wrong_flow_is_rejected() {
        let s =
            include_str!("../examples/lagrange.phy").replace("rate v = -omega", "rate v = omega");
        assert!(
            crate::dynamics::parse(&s)
                .err()
                .unwrap()
                .contains("Euler-Lagrange residual")
        );
    }
    #[test]
    fn rational_cancellation() {
        let src = include_str!("../examples/spring.phy")
            .replace("mass*(v^2+omega^2*x^2)/2", "v^2/3+omega^2*x^2/3");
        assert!(
            derive(&crate::dynamics::parse(&src).unwrap())
                .unwrap()
                .contains("dQ/dt = 0")
        );
    }
}
