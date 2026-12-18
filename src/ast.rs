//! Shared lexer and dimension-checked expression tree.
use crate::{Dim, Symbols, format_dim};
use std::collections::HashMap;

pub fn lex(line: &str) -> Vec<&str> {
    let line = line.split('#').next().unwrap();
    let mut it = line.char_indices().peekable();
    let mut out = Vec::new();
    while let Some((start, c)) = it.next() {
        if c.is_whitespace() {
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' {
            while it
                .next_if(|(_, x)| x.is_ascii_alphanumeric() || matches!(x, '_' | '.'))
                .is_some()
            {}
        } else if c.is_ascii_digit() || c == '.' {
            while it
                .next_if(|(_, x)| x.is_ascii_digit() || *x == '.')
                .is_some()
            {}
            if it.next_if(|(_, x)| matches!(x, 'e' | 'E')).is_some() {
                it.next_if(|(_, x)| matches!(x, '+' | '-'));
                while it.next_if(|(_, x)| x.is_ascii_digit()).is_some() {}
            }
        } else if matches!(c, '=' | '<' | '>') {
            it.next_if(|(_, x)| *x == '=');
        }
        let end = it.peek().map_or(line.len(), |(i, _)| *i);
        out.push(&line[start..end])
    }
    out
}

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Numeric,
    Integer,
    Real,
    Unit,
}
#[derive(Debug)]
pub struct Expr {
    pub dim: Dim,
    pub node: Node,
}
#[derive(Debug)]
pub enum Node {
    Number(String),
    Name(String, String),
    Binary(char, Box<Expr>, Box<Expr>),
    Power(Box<Expr>, u32),
    Function(String, Box<Expr>),
}
use Node::*;

impl Expr {
    fn number(value: &str, mode: Mode) -> Result<Self, String> {
        let n = if mode == Mode::Numeric {
            let x = value
                .parse::<f64>()
                .map_err(|_| format!("unknown quantity or invalid number: {value}"))?;
            if !x.is_finite() {
                return Err("non-finite literal".into());
            }
            format!("{x:?}f64")
        } else {
            if mode == Mode::Unit && value != "1" {
                return Err("expected an SI unit or 1".into());
            }
            value
                .parse::<u64>()
                .map_err(|_| format!("expected a declared symbol or integer, found {value}"))?
                .to_string()
        };
        Ok(Self {
            dim: [0; 7],
            node: Number(n),
        })
    }
    fn binary(self, op: char, rhs: Self, mode: Mode) -> Result<Self, String> {
        let mut dim = self.dim;
        if op == '/'
            && (mode == Mode::Integer
                || (mode == Mode::Real && !matches!(&rhs.node,Number(n) if n!="0")))
        {
            return Err("division requires real mode and a positive integer divisor".into());
        }
        if matches!(op, '+' | '-') {
            if mode == Mode::Unit {
                return Err("use products and quotients of units".into());
            }
            if dim != rhs.dim {
                return Err(format!(
                    "incompatible dimensions {} and {}",
                    format_dim(dim),
                    format_dim(rhs.dim)
                ));
            }
        } else {
            for (d, r) in dim.iter_mut().zip(rhs.dim) {
                *d = if op == '*' {
                    d.checked_add(r)
                } else {
                    d.checked_sub(r)
                }
                .ok_or("dimension overflow")?;
            }
        }
        Ok(Self {
            dim,
            node: Binary(op, Box::new(self), Box::new(rhs)),
        })
    }
    pub fn code(&self, mode: Mode) -> String {
        match &self.node {
            Number(n) if mode == Mode::Real => format!("({n} : Real)"),
            Number(n) | Name(_, n) => n.clone(),
            Binary(op, l, r) => format!("({} {op} {})", l.code(mode), r.code(mode)),
            Power(x, n) if mode == Mode::Numeric => format!("({}).powi({n})", x.code(mode)),
            Power(x, n) => format!("({} ^ {n})", x.code(mode)),
            Function(f, x) => format!("({}).{f}()", x.code(mode)),
        }
    }
    pub fn eval(&self, values: &HashMap<String, f64>) -> Result<f64, String> {
        let x = match &self.node {
            Number(n) => n
                .trim_end_matches("f64")
                .parse()
                .map_err(|_| "bad literal")?,
            Name(name, _) => *values
                .get(name)
                .ok_or_else(|| format!("missing value for {name}"))?,
            Power(a, n) => a.eval(values)?.powi(*n as i32),
            Function(f, a) => {
                let v = a.eval(values)?;
                match f.as_str() {
                    "sqrt" => v.sqrt(),
                    "cos" => v.cos(),
                    "sin" => v.sin(),
                    "exp" => v.exp(),
                    _ => unreachable!(),
                }
            }
            Binary(op, a, b) => {
                let (a, b) = (a.eval(values)?, b.eval(values)?);
                match op {
                    '+' => a + b,
                    '-' => a - b,
                    '*' => a * b,
                    '/' => a / b,
                    _ => unreachable!(),
                }
            }
        };
        if x.is_finite() {
            Ok(x)
        } else {
            Err("non-finite numerical result".into())
        }
    }
    pub fn proof(&self, rates: &HashMap<String, String>) -> String {
        match &self.node {
            Name(name, _) if rates.contains_key(name) => format!("({} t)", rates[name]),
            Name(..) | Number(_) => {
                format!("(hasDerivAt_const t ({} : Real))", self.code(Mode::Real))
            }
            Binary('/', a, b) => format!("({}.div_const {})", a.proof(rates), b.code(Mode::Real)),
            Binary(op, a, b) => {
                let method = match op {
                    '+' => "add",
                    '-' => "sub",
                    _ => "mul",
                };
                format!("({}.{method} {})", a.proof(rates), b.proof(rates))
            }
            Power(x, n) => format!("({}.fun_pow {n})", x.proof(rates)),
            Function(..) => unreachable!("numeric-only functions"),
        }
    }
}

struct Parser<'a> {
    words: &'a [&'a str],
    i: usize,
    vars: &'a Symbols,
    mode: Mode,
}
impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&'a str> {
        self.words.get(self.i).copied()
    }
    fn take(&mut self) -> Result<&'a str, String> {
        let t = self.peek().ok_or("expected an expression")?;
        self.i += 1;
        Ok(t)
    }
    fn group(&mut self) -> Result<Expr, String> {
        let x = self.parse(0)?;
        if self.peek() != Some(")") {
            return Err("expected ')'".into());
        }
        self.i += 1;
        Ok(x)
    }
    fn parse(&mut self, min: u8) -> Result<Expr, String> {
        let token = self.take()?;
        let mut lhs = match token {
            "(" => self.group()?,
            "-" if self.mode != Mode::Unit => {
                Expr::number("0", self.mode).and_then(|mut zero| {
                    let x = self.parse(3)?;
                    zero.dim = x.dim;
                    zero.binary('-', x, self.mode)
                })?
            }
            "sqrt" | "exp" | "sin" | "cos"
                if self.peek() == Some("(") && self.mode == Mode::Numeric =>
            {
                self.i += 1;
                let arg = self.group()?;
                let mut dim = arg.dim;
                if token == "sqrt" {
                    for d in &mut dim {
                        if *d % 2 != 0 {
                            return Err("sqrt requires even SI exponents".into());
                        }
                        *d /= 2
                    }
                } else if dim != [0; 7] {
                    return Err(format!("{token} requires a dimensionless argument"));
                }
                Expr {
                    dim,
                    node: Function(token.into(), Box::new(arg)),
                }
            }
            name => {
                if let Some((dim, code)) = self.vars.get(name) {
                    Expr {
                        dim: *dim,
                        node: Name(name.into(), code.clone()),
                    }
                } else {
                    Expr::number(name, self.mode)?
                }
            }
        };
        loop {
            let prec = match self.peek() {
                Some("+" | "-") => 1,
                Some("*" | "/") => 2,
                Some("^") => 4,
                _ => break,
            };
            if prec < min {
                break;
            }
            let op = self.take()?;
            if op == "^" {
                let n = self
                    .take()?
                    .parse::<u32>()
                    .ok()
                    .filter(|n| *n <= 32)
                    .ok_or("expected a literal exponent from 0 to 32")?;
                if self.peek() == Some("^") {
                    return Err("group nested powers with parentheses".into());
                }
                let mut dim = lhs.dim;
                for d in &mut dim {
                    *d = d.checked_mul(n as i32).ok_or("dimension overflow")?
                }
                lhs = Expr {
                    dim,
                    node: Power(Box::new(lhs), n),
                }
            } else {
                let rhs = self.parse(prec + 1)?;
                lhs = lhs.binary(op.chars().next().unwrap(), rhs, self.mode)?
            }
        }
        Ok(lhs)
    }
}
pub fn parse(words: &[&str], vars: &Symbols, mode: Mode) -> Result<Expr, String> {
    if words.len() > 256 {
        return Err("expression exceeds 256 tokens".into());
    }
    let mut p = Parser {
        words,
        i: 0,
        vars,
        mode,
    };
    let x = p.parse(0)?;
    if let Some(t) = p.peek() {
        return Err(format!("unexpected '{t}' at expression token {}", p.i + 1));
    }
    Ok(x)
}
pub fn emit(words: &[&str], vars: &Symbols, mode: Mode) -> Result<crate::Quantity, String> {
    let x = parse(words, vars, mode)?;
    Ok((x.dim, x.code(mode)))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn number(s: &str) -> Result<f64, String> {
        parse(&lex(s), &crate::symbols("1.0f64"), Mode::Numeric)?.eval(&HashMap::new())
    }
    #[test]
    fn precedence_and_literals() {
        for (s, want) in [
            ("-3^2", -9.),
            ("(-3)^2", 9.),
            ("1e-3*1000", 1.),
            ("8/2/2", 2.),
            ("2*(3+4)", 14.),
            ("sqrt(9)+cos(0)+sin(0)+exp(0)", 5.),
        ] {
            assert_eq!(number(s).unwrap(), want)
        }
    }
    #[test]
    fn bad_math() {
        for s in [
            "sqrt(m)", "cos(kg)", "(1+2", "2^^2", "3^2^3", "2^33", "1/0", "sqrt(-1)", "2m", "m+s",
            "m^0.5", "1e-", "sin()",
        ] {
            assert!(number(s).is_err(), "{s}")
        }
    }
    #[test]
    fn dimensions_scale() {
        let units = crate::symbols("1");
        for n in 0..=32 {
            let x = parse(&lex(&format!("(m/s)^{n}")), &units, Mode::Unit).unwrap();
            assert_eq!(x.dim, [0, n, -n, 0, 0, 0, 0]);
        }
    }
}
