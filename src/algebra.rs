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
    out.push_str(&format!(
        "dQ/dt = {} [{}]\n",
        p.dt(m)?.show(),
        format_dim(dim)
    ));
    Ok(crate::vectors::readable(&out))
}

// For one autonomous coordinate, E = v dL/dv - L. Require that the
// supplied flow satisfies the Euler-Lagrange equation identically.
pub fn energy(m: &Model, q: &str, v: &str) -> Result<(String, String)> {
    if m.equations.len() != 2 || q == v || !m.rates.contains_key(q) || !m.rates.contains_key(v) {
        return Err("expected exactly one coordinate and its velocity".into());
    }
    let qdot = &m.equations.iter().find(|(name, _)| name == q).unwrap().1;
    if !matches!(&qdot.node,Node::Name(name,_) if name==v) {
        return Err(format!("expected rate {q} = {v}"));
    }
    if m.invariant.dim != [1, 2, -2, 0, 0, 0, 0] {
        return Err("Lagrangian must have energy dimensions".into());
    }
    let l = Poly::from_expr(&m.invariant)?;
    let p = l.partial(v)?;
    let residual = p.dt(m)?.add(&l.partial(q)?, -1)?;
    if !residual.terms.is_empty() {
        return Err(format!("Euler-Lagrange residual: {}", residual.show()));
    }
    let e = Poly::name(v).mul(&p)?.add(&l, -1)?;
    Ok((p.show(), e.show()))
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
