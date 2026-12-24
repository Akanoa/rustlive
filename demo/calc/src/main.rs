use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
enum Token { Num(f64), Ident(String), Op(char), LParen, RParen, Comma }

#[derive(Debug, Clone, PartialEq)]
enum CalcError {
    BadChar { ch: char, pos: usize },
    UnexpectedEnd,
    Unexpected(Token),
    UnknownVar(String),
    UnknownFn(String),
    Arity { name: String, want: usize, got: usize },
    DivByZero,
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CalcError::BadChar { ch, pos } => write!(f, "bad character '{ch}' at {pos}"),
            CalcError::UnexpectedEnd => write!(f, "unexpected end of input"),
            CalcError::Unexpected(t) => write!(f, "unexpected token {t:?}"),
            CalcError::UnknownVar(v) => write!(f, "unknown variable {v}"),
            CalcError::UnknownFn(v) => write!(f, "unknown function {v}"),
            CalcError::Arity { name, want, got } => write!(f, "{name} takes {want} arguments, got {got}"),
            CalcError::DivByZero => write!(f, "division by zero"),
        }
    }
}

#[derive(Debug, Clone)]
enum Expr {
    Num(f64),
    Var(String),
    Neg(Box<Expr>),
    Bin(Box<Expr>, char, Box<Expr>),
    Call(String, Vec<Expr>),
}

fn tokenize(src: &str) -> Result<Vec<Token>, CalcError> {
    let chars: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            ' ' | '\t' => i += 1,
            '0'..='9' | '.' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    i += 1;
                }
                let text: String = chars[start..i].iter().collect();
                out.push(Token::Num(text.parse().map_err(|_| CalcError::BadChar { ch: c, pos: start })?));
            }
            c if c.is_alphabetic() => {
                let mut name = String::new();
                while i < chars.len() && chars[i].is_alphanumeric() {
                    name.push(chars[i]);
                    i += 1;
                }
                out.push(Token::Ident(name));
            }
            '+' | '-' | '*' | '/' | '^' | '=' => { out.push(Token::Op(c)); i += 1; }
            '(' => { out.push(Token::LParen); i += 1; }
            ')' => { out.push(Token::RParen); i += 1; }
            ',' => { out.push(Token::Comma); i += 1; }
            _ => return Err(CalcError::BadChar { ch: c, pos: i }),
        }
    }
    Ok(out)
}

struct Parser { tokens: Vec<Token>, pos: usize }

impl Parser {
    fn new(tokens: Vec<Token>) -> Self { Parser { tokens, pos: 0 } }
    fn peek(&self) -> Option<&Token> { self.tokens.get(self.pos) }
    fn next(&mut self) -> Option<Token> {
        let t = self.tokens.get(self.pos).cloned();
        self.pos += 1;
        t
    }
    fn power(op: char) -> Option<(u8, u8)> {
        match op {
            '+' | '-' => Some((1, 2)),
            '*' | '/' => Some((3, 4)),
            '^' => Some((6, 5)),
            _ => None,
        }
    }
    fn expr(&mut self, min: u8) -> Result<Expr, CalcError> {
        let mut lhs = self.atom()?;
        while let Some(Token::Op(op)) = self.peek() {
            let op = *op;
            let Some((l, r)) = Parser::power(op) else { break };
            if l < min { break; }
            self.next();
            let rhs = self.expr(r)?;
            lhs = Expr::Bin(Box::new(lhs), op, Box::new(rhs));
        }
        Ok(lhs)
    }
    fn atom(&mut self) -> Result<Expr, CalcError> {
        match self.next().ok_or(CalcError::UnexpectedEnd)? {
            Token::Num(n) => Ok(Expr::Num(n)),
            Token::Op('-') => Ok(Expr::Neg(Box::new(self.expr(5)?))),
            Token::Ident(name) => {
                if self.peek() != Some(&Token::LParen) { return Ok(Expr::Var(name)); }
                self.next();
                let mut args = vec![];
                if self.peek() == Some(&Token::RParen) { self.next(); return Ok(Expr::Call(name, args)); }
                loop {
                    args.push(self.expr(0)?);
                    match self.next() {
                        Some(Token::Comma) => continue,
                        Some(Token::RParen) => break,
                        Some(t) => return Err(CalcError::Unexpected(t)),
                        None => return Err(CalcError::UnexpectedEnd),
                    }
                }
                Ok(Expr::Call(name, args))
            }
            Token::LParen => {
                let e = self.expr(0)?;
                match self.next() {
                    Some(Token::RParen) => Ok(e),
                    Some(t) => Err(CalcError::Unexpected(t)),
                    None => Err(CalcError::UnexpectedEnd),
                }
            }
            t => Err(CalcError::Unexpected(t)),
        }
    }
}

#[derive(Default)]
struct Env { vars: HashMap<String, f64>, evals: usize }

trait Function {
    fn name(&self) -> &str;
    fn arity(&self) -> usize { 1 }
    fn apply(&self, args: &[f64]) -> f64;
}
struct Sqrt;
struct Max;
impl Function for Sqrt {
    fn name(&self) -> &str { "sqrt" }
    fn apply(&self, args: &[f64]) -> f64 { args[0].sqrt() }
}
impl Function for Max {
    fn name(&self) -> &str { "max" }
    fn arity(&self) -> usize { 2 }
    fn apply(&self, args: &[f64]) -> f64 { args[0].max(args[1]) }
}
fn functions() -> Vec<Box<dyn Function>> { vec![Box::new(Sqrt), Box::new(Max)] }

impl Env {
    fn eval(&mut self, e: &Expr) -> Result<f64, CalcError> {
        self.evals += 1;
        Ok(match e {
            Expr::Num(n) => *n,
            Expr::Var(v) => *self.vars.get(v).ok_or_else(|| CalcError::UnknownVar(v.clone()))?,
            Expr::Neg(e) => -self.eval(e)?,
            Expr::Bin(a, op, b) => {
                let (x, y) = (self.eval(a)?, self.eval(b)?);
                match op {
                    '+' => x + y,
                    '-' => x - y,
                    '*' => x * y,
                    '/' if y == 0.0 => return Err(CalcError::DivByZero),
                    '/' => x / y,
                    '^' => x.powf(y),
                    _ => unreachable!("operator {op}"),
                }
            }
            Expr::Call(name, args) => {
                let fs = functions();
                let f = fs.iter().find(|f| f.name() == name.as_str()).ok_or_else(|| CalcError::UnknownFn(name.clone()))?;
                if args.len() != f.arity() {
                    return Err(CalcError::Arity { name: name.clone(), want: f.arity(), got: args.len() });
                }
                let vals = args.iter().map(|a| self.eval(a)).collect::<Result<Vec<_>, _>>()?;
                f.apply(&vals)
            }
        })
    }
    fn line(&mut self, src: &str) -> Result<f64, CalcError> {
        let (target, body) = match src.split_once('=') {
            Some((name, body)) => (Some(name.trim().to_string()), body),
            None => (None, src),
        };
        let mut p = Parser::new(tokenize(body)?);
        let e = p.expr(0)?;
        if let Some(t) = p.next() { return Err(CalcError::Unexpected(t)); }
        let v = self.eval(&e)?;
        if let Some(name) = target { self.vars.insert(name, v); }
        Ok(v)
    }
}

fn main() {
    let mut env = Env::default();
    let script = "x = 3\ny = x * (2 + 4) ^ 2\ny / 4 - -1\nsqrt(y + 13) + max(x, 10)\n2 ^ 3 ^ 2\n1 / (x - 3)\nfoo + 1\nsqrt(1, 2)\n3 $ 4\n(1 + 2";
    for (n, line) in script.lines().enumerate() {
        match env.line(line) {
            Ok(v) => println!("{:>2}: {:<28} = {:.3}", n + 1, line, v),
            Err(e) => println!("{:>2}: {:<28} ! {}", n + 1, line, e),
        }
    }
    let mut names: Vec<_> = env.vars.iter().collect();
    names.sort_by(|a, b| a.0.cmp(b.0));
    println!("{names:?} after {} evals", env.evals);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(s: &str) -> Result<f64, CalcError> { Env::default().line(s) }

    #[test]
    fn precedence() { assert_eq!(run("1 + 2 * 3"), Ok(7.0)); assert_eq!(run("(1 + 2) * 3"), Ok(9.0)); }
    #[test]
    fn right_assoc() { assert_eq!(run("2 ^ 3 ^ 2"), Ok(512.0)); }
    #[test]
    fn negation() { assert_eq!(run("-2 * -3"), Ok(6.0)); assert_eq!(run("-2 ^ 2"), Ok(-4.0)); }
    #[test]
    fn functions_work() { assert_eq!(run("max(2, sqrt(16))"), Ok(4.0)); }
    #[test]
    fn variables() {
        let mut e = Env::default();
        assert_eq!(e.line("a = 4"), Ok(4.0));
        assert_eq!(e.line("a * a"), Ok(16.0));
        assert_eq!(run("a"), Err(CalcError::UnknownVar("a".to_string())));
    }
    #[test]
    fn errors() {
        assert_eq!(run("1 / 0"), Err(CalcError::DivByZero));
        assert_eq!(run("(1"), Err(CalcError::UnexpectedEnd));
        assert_eq!(run("1 # 2"), Err(CalcError::BadChar { ch: '#', pos: 2 }));
        assert!(matches!(run("max(1)"), Err(CalcError::Arity { want: 2, got: 1, .. })));
    }
}
