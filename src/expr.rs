//! Expressions used by behavior scripts: numbers, "text", references like
//! `score`, `global.lives` or `Player.position.x`, the operators + - * / % ^,
//! brackets and a few functions.

use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Num(f64),
    Str(String),
}

impl Value {
    pub fn num(&self) -> Result<f64, String> {
        match self {
            Value::Num(n) => Ok(*n),
            Value::Str(s) => Err(format!("\"{s}\" is text, but a number is needed")),
        }
    }

    /// Numbers are true when not 0; text is true when it is "true".
    pub fn truthy(&self) -> bool {
        match self {
            Value::Num(n) => *n != 0.0,
            Value::Str(s) => s == "true",
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Value::Num(n) => write!(f, "{n}"),
            Value::Str(s) => write!(f, "{s}"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Pow,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Num(f64),
    Str(String),
    /// `a`, `a.b` or `a.b.c`
    Ref(Vec<String>),
    Neg(Box<Expr>),
    Bin(Op, Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
}

/// What an expression can look at: variables, objects and randomness.
pub trait Env {
    fn get(&mut self, path: &[String]) -> Result<Value, String>;
    fn random(&mut self) -> f64;
}

pub fn binary(op: Op, a: Value, b: Value) -> Result<Value, String> {
    // `+` joins text if either side is text
    if op == Op::Add && (matches!(a, Value::Str(_)) || matches!(b, Value::Str(_))) {
        return Ok(Value::Str(format!("{a}{b}")));
    }
    let (a, b) = (a.num()?, b.num()?);
    Ok(Value::Num(match op {
        Op::Add => a + b,
        Op::Sub => a - b,
        Op::Mul => a * b,
        Op::Div => {
            if b == 0.0 {
                return Err("divided by zero".into());
            }
            a / b
        }
        Op::Rem => {
            if b == 0.0 {
                return Err("divided by zero".into());
            }
            a % b
        }
        Op::Pow => a.powf(b),
    }))
}

pub fn eval(expr: &Expr, env: &mut dyn Env) -> Result<Value, String> {
    match expr {
        Expr::Num(n) => Ok(Value::Num(*n)),
        Expr::Str(s) => Ok(Value::Str(s.clone())),
        Expr::Ref(path) => env.get(path),
        Expr::Neg(inner) => Ok(Value::Num(-eval(inner, env)?.num()?)),
        Expr::Bin(op, a, b) => {
            let a = eval(a, env)?;
            let b = eval(b, env)?;
            binary(*op, a, b)
        }
        Expr::Call(name, args) => {
            let mut values = Vec::new();
            for arg in args {
                values.push(eval(arg, env)?.num()?);
            }
            call(name, &values, env)
        }
    }
}

fn call(name: &str, args: &[f64], env: &mut dyn Env) -> Result<Value, String> {
    let need = |n: usize| {
        if args.len() == n { Ok(()) } else { Err(format!("{name}() needs {n} value(s)")) }
    };
    let n = match name {
        "abs" => { need(1)?; args[0].abs() }
        "round" => { need(1)?; args[0].round() }
        "floor" => { need(1)?; args[0].floor() }
        "ceil" => { need(1)?; args[0].ceil() }
        "sqrt" => { need(1)?; args[0].sqrt() }
        "sin" => { need(1)?; args[0].sin() }
        "cos" => { need(1)?; args[0].cos() }
        "tan" => { need(1)?; args[0].tan() }
        "pow" => { need(2)?; args[0].powf(args[1]) }
        "min" | "max" => {
            if args.is_empty() {
                return Err(format!("{name}() needs at least one value"));
            }
            let pick = if name == "min" { f64::min } else { f64::max };
            args.iter().copied().fold(args[0], pick)
        }
        // random() is 0..1, random(a, b) is a..b
        "random" => match args.len() {
            0 => env.random(),
            2 => args[0] + env.random() * (args[1] - args[0]),
            _ => return Err("random() needs no values or two".into()),
        },
        _ => return Err(format!("unknown function `{name}`")),
    };
    if n.is_finite() { Ok(Value::Num(n)) } else { Err(format!("{name}() did not give a number")) }
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Num(f64),
    Str(String),
    Ident(String),
    Sym(char),
}

fn tokenize(src: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = src.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() || (c == '.' && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit())) {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            let text: String = chars[start..i].iter().collect();
            tokens.push(Token::Num(text.parse().map_err(|_| format!("bad number `{text}`"))?));
        } else if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            tokens.push(Token::Ident(chars[start..i].iter().collect()));
        } else if c == '"' || c == '\'' {
            let start = i + 1;
            i = start;
            while i < chars.len() && chars[i] != c {
                i += 1;
            }
            if i >= chars.len() {
                return Err("text is missing its closing quote".into());
            }
            tokens.push(Token::Str(chars[start..i].iter().collect()));
            i += 1;
        } else if "+-*/%^(),.".contains(c) {
            tokens.push(Token::Sym(c));
            i += 1;
        } else {
            return Err(format!("unexpected `{c}`"));
        }
    }
    Ok(tokens)
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn eat(&mut self, sym: char) -> bool {
        if self.peek() == Some(&Token::Sym(sym)) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn sum(&mut self) -> Result<Expr, String> {
        let mut left = self.product()?;
        loop {
            let op = if self.eat('+') { Op::Add } else if self.eat('-') { Op::Sub } else { return Ok(left) };
            left = Expr::Bin(op, Box::new(left), Box::new(self.product()?));
        }
    }

    fn product(&mut self) -> Result<Expr, String> {
        let mut left = self.unary()?;
        loop {
            let op = if self.eat('*') {
                Op::Mul
            } else if self.eat('/') {
                Op::Div
            } else if self.eat('%') {
                Op::Rem
            } else {
                return Ok(left);
            };
            left = Expr::Bin(op, Box::new(left), Box::new(self.unary()?));
        }
    }

    fn unary(&mut self) -> Result<Expr, String> {
        if self.eat('-') {
            return Ok(Expr::Neg(Box::new(self.unary()?)));
        }
        if self.eat('+') {
            return self.unary();
        }
        let base = self.primary()?;
        if self.eat('^') {
            return Ok(Expr::Bin(Op::Pow, Box::new(base), Box::new(self.unary()?)));
        }
        Ok(base)
    }

    fn primary(&mut self) -> Result<Expr, String> {
        let token = self.tokens.get(self.pos).cloned().ok_or("the expression ends too early")?;
        self.pos += 1;
        match token {
            Token::Num(n) => Ok(Expr::Num(n)),
            Token::Str(s) => Ok(Expr::Str(s)),
            Token::Sym('(') => {
                let inner = self.sum()?;
                if !self.eat(')') {
                    return Err("missing `)`".into());
                }
                Ok(inner)
            }
            Token::Ident(name) => {
                if self.eat('(') {
                    let mut args = Vec::new();
                    if !self.eat(')') {
                        loop {
                            args.push(self.sum()?);
                            if self.eat(')') {
                                break;
                            }
                            if !self.eat(',') {
                                return Err("expected `,` or `)`".into());
                            }
                        }
                    }
                    return Ok(Expr::Call(name, args));
                }
                let mut path = vec![name];
                while self.eat('.') {
                    match self.tokens.get(self.pos) {
                        Some(Token::Ident(part)) => path.push(part.clone()),
                        _ => return Err("expected a name after `.`".into()),
                    }
                    self.pos += 1;
                }
                if path.len() > 3 {
                    return Err(format!("`{}` has too many parts", path.join(".")));
                }
                Ok(Expr::Ref(path))
            }
            Token::Sym(c) => Err(format!("unexpected `{c}`")),
        }
    }
}

pub fn parse(src: &str) -> Result<Expr, String> {
    let mut parser = Parser { tokens: tokenize(src)?, pos: 0 };
    if parser.tokens.is_empty() {
        return Err("the expression is empty".into());
    }
    let expr = parser.sum()?;
    match parser.peek() {
        None => Ok(expr),
        Some(token) => Err(format!("unexpected {token:?}")),
    }
}

/// Parses something that can be assigned to: `score`, `global.lives`, `Player.position.x`.
pub fn parse_reference(src: &str) -> Result<Vec<String>, String> {
    match parse(src)? {
        Expr::Ref(path) => Ok(path),
        _ => Err(format!("`{src}` can't be changed. Use a variable like score or a property like self.position.x")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct NoEnv;
    impl Env for NoEnv {
        fn get(&mut self, path: &[String]) -> Result<Value, String> {
            if path == ["x"] { Ok(Value::Num(4.0)) } else { Err(format!("no {}", path.join("."))) }
        }
        fn random(&mut self) -> f64 {
            0.5
        }
    }

    fn run(src: &str) -> Result<Value, String> {
        eval(&parse(src)?, &mut NoEnv)
    }

    #[test]
    fn follows_the_order_of_operations() {
        assert_eq!(run("1 + 2 * 3"), Ok(Value::Num(7.0)));
        assert_eq!(run("(1 + 2) * 3"), Ok(Value::Num(9.0)));
        assert_eq!(run("-(2 ^ 3)"), Ok(Value::Num(-8.0)));
        assert_eq!(run("2 ^ 3 ^ 2"), Ok(Value::Num(512.0)));
        assert_eq!(run("10 % 4"), Ok(Value::Num(2.0)));
    }

    #[test]
    fn reads_references_and_calls_functions() {
        assert_eq!(run("x * 2"), Ok(Value::Num(8.0)));
        assert_eq!(run("max(1, x, 3)"), Ok(Value::Num(4.0)));
        assert_eq!(run("random(10, 20)"), Ok(Value::Num(15.0)));
        assert!(run("nothing").is_err());
    }

    #[test]
    fn joins_text() {
        assert_eq!(run("\"Score: \" + x"), Ok(Value::Str("Score: 4".into())));
        assert!(run("\"a\" * 2").is_err());
    }

    #[test]
    fn reports_mistakes() {
        assert!(run("1 +").is_err());
        assert!(run("(1 + 2").is_err());
        assert!(run("1 / 0").is_err());
        assert!(run("foo(1)").is_err());
        assert!(run("").is_err());
        assert!(run("1 2").is_err());
        assert!(run("a.b.c.d").is_err());
    }

    #[test]
    fn references_for_assignment() {
        assert_eq!(parse_reference("self.position.x"), Ok(vec!["self".into(), "position".into(), "x".into()]));
        assert!(parse_reference("1 + 2").is_err());
    }
}
