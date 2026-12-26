// SPDX-License-Identifier: GPL-3.0-or-later
//! Normalized MathNode AST + bounded recursive-descent parsers
//! Supports LaTeX, MathML, Typst, ASCII, Chemistry notation
//! MAX_DEPTH = 64, MAX_TOKENS = 4096, zero panics on malformed input

pub const MAX_DEPTH: usize = 64;
pub const MAX_TOKENS: usize = 4096;

/// Normalized AST node
#[derive(Debug, Clone, PartialEq)]
pub enum MathNode {
    /// Number literal
    Num(String),
    /// Identifier / variable
    Ident(String),
    /// Operator
    Op(String),
    /// Grouped expression
    Group(Box<MathNode>),
    /// Fraction: numerator / denominator
    Frac(Box<MathNode>, Box<MathNode>),
    /// Square root
    Sqrt(Box<MathNode>),
    /// Root with index: nth root of x
    Root(Box<MathNode>, Box<MathNode>),
    /// Superscript: base^exp
    Sup(Box<MathNode>, Box<MathNode>),
    /// Subscript: base_sub
    Sub(Box<MathNode>, Box<MathNode>),
    /// Both sub and superscript
    SubSup(Box<MathNode>, Box<MathNode>, Box<MathNode>),
    /// Under/over (limits): \sum_{i=1}^{n}
    Under(Box<MathNode>, Box<MathNode>),
    Over(Box<MathNode>, Box<MathNode>),
    UnderOver(Box<MathNode>, Box<MathNode>, Box<MathNode>),
    /// Matrix / table (môi trường mặc định `matrix`)
    Matrix(Vec<Vec<MathNode>>),
    /// Matrix / cases giữ nguyên tên môi trường (`pmatrix`, `bmatrix`, `vmatrix`, `cases`, `matrix`…)
    EnvMatrix {
        env: String,
        rows: Vec<Vec<MathNode>>,
    },
    /// Function call: name(args)
    Func(String, Vec<MathNode>),
    /// Text span (for \text{...})
    Text(String),
    /// Sequence (mrow equivalent)
    Seq(Vec<MathNode>),
    /// Chemical formula
    Chem(String),
}

/// Simple LaTeX parser — bounded, zero-panic
pub struct LatexParser<'a> {
    input: &'a [char],
    pos: usize,
    depth: usize,
    token_count: usize,
}

impl<'a> LatexParser<'a> {
    pub fn new(input: &'a str, storage: &'a mut Vec<char>) -> Self {
        storage.clear();
        storage.extend(input.chars());
        Self {
            input: storage,
            pos: 0,
            depth: 0,
            token_count: 0,
        }
    }

    fn peek(&self) -> Option<char> {
        self.input.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<char> {
        let c = self.peek();
        if c.is_some() {
            self.pos += 1;
            self.token_count += 1;
            if self.token_count > MAX_TOKENS {
                return None;
            }
        }
        c
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(' ') | Some('\t') | Some('\n')) {
            self.pos += 1;
        }
    }

    fn enter_depth(&mut self) -> Option<()> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return None;
        }
        Some(())
    }

    fn leave_depth(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }

    /// Parse a full expression into a Seq (dừng khi gặp `}` hoặc hết chuỗi).
    pub fn parse(&mut self) -> Option<MathNode> {
        self.enter_depth()?;
        self.skip_ws();
        let mut nodes = Vec::new();
        while self.pos < self.input.len() {
            if self.token_count > MAX_TOKENS || self.depth > MAX_DEPTH {
                self.leave_depth();
                return None;
            }
            if self.peek() == Some('}') {
                break;
            }
            match self.parse_postfix() {
                Some(n) => nodes.push(n),
                None => {
                    self.leave_depth();
                    return None;
                }
            }
            self.skip_ws();
        }
        self.leave_depth();
        if nodes.is_empty() {
            None
        } else if nodes.len() == 1 {
            Some(nodes.pop().unwrap())
        } else {
            Some(MathNode::Seq(nodes))
        }
    }

    /// MATH-1: gắn hậu tố `^` / `_` thành `Sup` / `Sub` / `SubSup` / `UnderOver` ngay khi phân tích.
    fn parse_postfix(&mut self) -> Option<MathNode> {
        self.enter_depth()?;
        let Some(mut base) = self.parse_atom() else {
            self.leave_depth();
            return None;
        };
        let mut sub: Option<MathNode> = None;
        let mut sup: Option<MathNode> = None;
        loop {
            self.skip_ws();
            match self.peek() {
                Some('^') if sup.is_none() => {
                    self.next();
                    let Some(arg) = self.parse_script_arg() else {
                        self.leave_depth();
                        return None;
                    };
                    sup = Some(arg);
                }
                Some('_') if sub.is_none() => {
                    self.next();
                    let Some(arg) = self.parse_script_arg() else {
                        self.leave_depth();
                        return None;
                    };
                    sub = Some(arg);
                }
                _ => break,
            }
        }
        let is_big_op =
            matches!(&base, MathNode::Ident(s) if matches!(s.as_str(), "∑" | "∫" | "∏"));
        base = match (sub, sup) {
            (Some(s), Some(e)) if is_big_op => {
                MathNode::UnderOver(Box::new(base), Box::new(s), Box::new(e))
            }
            (Some(s), None) if is_big_op => MathNode::Under(Box::new(base), Box::new(s)),
            (None, Some(e)) if is_big_op => MathNode::Over(Box::new(base), Box::new(e)),
            (Some(s), Some(e)) => MathNode::SubSup(Box::new(base), Box::new(s), Box::new(e)),
            (Some(s), None) => MathNode::Sub(Box::new(base), Box::new(s)),
            (None, Some(e)) => MathNode::Sup(Box::new(base), Box::new(e)),
            (None, None) => base,
        };
        self.leave_depth();
        Some(base)
    }

    /// Đối số sau `^` / `_`: một nhóm `{...}` hoặc đúng một nguyên tử đơn (`x^2`, `x^n`, `x^\alpha`).
    fn parse_script_arg(&mut self) -> Option<MathNode> {
        self.enter_depth()?;
        self.skip_ws();
        let res = match self.peek() {
            Some('{') => self.parse_braced(),
            Some('\\') => self.parse_command(),
            Some('0'..='9') => self.next().map(|c| MathNode::Num(c.to_string())),
            Some('a'..='z' | 'A'..='Z') => self.next().map(|c| MathNode::Ident(c.to_string())),
            Some('}') | None => None,
            Some(_) => self.next().map(|c| MathNode::Op(c.to_string())),
        };
        self.leave_depth();
        res
    }

    fn parse_atom(&mut self) -> Option<MathNode> {
        self.enter_depth()?;
        self.skip_ws();
        let Some(c) = self.peek() else {
            self.leave_depth();
            return None;
        };

        let res = match c {
            '\\' => self.parse_command(),
            '{' => {
                self.next();
                let inner = self.parse();
                if inner.is_some() && self.peek() == Some('}') {
                    self.next();
                    inner.map(|n| MathNode::Group(Box::new(n)))
                } else {
                    None
                }
            }
            // E57: `}` là KÝ TỰ KẾT THÚC của nhóm đang mở — dừng atom (không nuốt thành Op).
            '}' => None,
            '^' => {
                self.next();
                Some(MathNode::Op("^".into()))
            }
            '_' => {
                self.next();
                Some(MathNode::Op("_".into()))
            }
            '0'..='9' => {
                let start = self.pos;
                while matches!(self.peek(), Some('0'..='9') | Some('.')) {
                    self.next();
                }
                let s: String = self.input[start..self.pos].iter().collect();
                Some(MathNode::Num(s))
            }
            'a'..='z' | 'A'..='Z' => {
                let start = self.pos;
                while matches!(self.peek(), Some('a'..='z') | Some('A'..='Z')) {
                    self.next();
                }
                let s: String = self.input[start..self.pos].iter().collect();
                Some(MathNode::Ident(s))
            }
            _ => {
                self.next();
                Some(MathNode::Op(c.to_string()))
            }
        };
        self.leave_depth();
        res
    }

    /// Đọc nguyên văn chuỗi bên trong `{...}` (giữ trọn dấu tiếng Việt, khoảng trắng và ngoặc lồng)
    /// cho `\text{...}`, `\textrm{...}`, `\mbox{...}`, `\textbf{...}` và tên môi trường `\begin{...}`.
    fn parse_raw_braced(&mut self) -> Option<String> {
        self.skip_ws();
        if self.peek() != Some('{') {
            return None;
        }
        self.next();
        let mut out = String::new();
        let mut brace_depth = 1usize;
        while let Some(c) = self.next() {
            match c {
                '{' => {
                    brace_depth += 1;
                    if brace_depth > MAX_DEPTH {
                        return None;
                    }
                    out.push(c);
                }
                '}' => {
                    brace_depth -= 1;
                    if brace_depth == 0 {
                        return Some(out);
                    }
                    out.push(c);
                }
                _ => out.push(c),
            }
        }
        None
    }

    fn parse_command(&mut self) -> Option<MathNode> {
        self.enter_depth()?;
        self.next(); // consume backslash
        let start = self.pos;
        while matches!(self.peek(), Some('a'..='z') | Some('A'..='Z')) {
            self.next();
        }
        if start == self.pos {
            // Non-letter command like \{ \} \\ etc
            let res = self.next().map(|c| MathNode::Op(c.to_string()));
            self.leave_depth();
            return res;
        }
        let cmd: String = self.input[start..self.pos].iter().collect();

        let res = match cmd.as_str() {
            "frac" => (|| {
                let num = self.parse_braced()?;
                let den = self.parse_braced()?;
                Some(MathNode::Frac(Box::new(num), Box::new(den)))
            })(),
            "sqrt" => (|| {
                if self.peek() == Some('[') {
                    self.next();
                    let idx = self.parse_until(']')?;
                    if self.peek() != Some(']') {
                        return None;
                    }
                    self.next();
                    let x = self.parse_braced()?;
                    Some(MathNode::Root(Box::new(idx), Box::new(x)))
                } else {
                    let x = self.parse_braced()?;
                    Some(MathNode::Sqrt(Box::new(x)))
                }
            })(),
            "text" | "textrm" | "mbox" | "textbf" => self.parse_raw_braced().map(MathNode::Text),
            "vec" | "hat" | "bar" | "tilde" | "dot" | "ddot" | "overline" | "underline" => self
                .parse_braced()
                .map(|arg| MathNode::Func(cmd, vec![arg])),
            "sum" | "int" | "prod" => {
                let op = match cmd.as_str() {
                    "sum" => "∑",
                    "int" => "∫",
                    _ => "∏",
                };
                Some(MathNode::Ident(op.to_string()))
            }
            "begin" => self.parse_begin_env(),
            "left" | "right" => {
                self.skip_ws();
                if self.peek() == Some('.') {
                    self.next();
                    self.parse_atom()
                } else {
                    self.parse_atom()
                }
            }
            _ => Some(MathNode::Ident(format!("\\{}", cmd))),
        };
        self.leave_depth();
        res
    }

    /// Phân tích `\begin{matrix|pmatrix|bmatrix|vmatrix|cases} ... \end{...}` → `MathNode::EnvMatrix`.
    fn parse_begin_env(&mut self) -> Option<MathNode> {
        let env_name = self.parse_raw_braced()?.trim().to_string();
        if env_name.is_empty() {
            return None;
        }
        let end_tag: Vec<char> = format!("\\end{{{env_name}}}").chars().collect();
        let body_start = self.pos;
        let mut body_end = None;
        while self.pos + end_tag.len() <= self.input.len() {
            if self.input[self.pos..self.pos + end_tag.len()] == end_tag[..] {
                body_end = Some(self.pos);
                self.pos += end_tag.len();
                break;
            }
            self.pos += 1;
            self.token_count += 1;
            if self.token_count > MAX_TOKENS {
                return None;
            }
        }
        let end = body_end?;
        let body: String = self.input[body_start..end].iter().collect();
        let mut rows = Vec::new();
        for raw_row in body.split("\\\\") {
            let trimmed = raw_row.trim();
            if trimmed.is_empty() {
                continue;
            }
            let mut cells = Vec::new();
            for raw_cell in trimmed.split('&') {
                let cell = raw_cell.trim();
                if cell.is_empty() {
                    cells.push(MathNode::Ident(String::new()));
                } else {
                    cells.push(parse_latex_with_depth(cell, self.depth)?);
                }
            }
            rows.push(cells);
        }
        if rows.is_empty() {
            return None;
        }
        Some(MathNode::EnvMatrix {
            env: env_name,
            rows,
        })
    }

    fn parse_braced(&mut self) -> Option<MathNode> {
        self.enter_depth()?;
        self.skip_ws();
        let res = if self.peek() == Some('{') {
            self.next();
            let inner = self.parse();
            if inner.is_some() && self.peek() == Some('}') {
                self.next();
                inner
            } else {
                None
            }
        } else {
            self.parse_atom()
        };
        self.leave_depth();
        res
    }

    fn parse_until(&mut self, end: char) -> Option<MathNode> {
        let start = self.pos;
        while self.peek().is_some() && self.peek() != Some(end) {
            self.next();
        }
        if start == self.pos {
            return None;
        }
        let s: String = self.input[start..self.pos].iter().collect();
        Some(MathNode::Ident(s))
    }
}

/// Gỡ cặp dấu bọc ngoài (`$$...$$`, `$...$`, `\[...\]`, `\(...\)`) nếu có.
pub fn strip_math_delimiters(input: &str) -> &str {
    let s = input.trim();
    for (open, close) in [("$$", "$$"), ("\\[", "\\]"), ("\\(", "\\)"), ("$", "$")] {
        if s.len() > open.len() + close.len() && s.starts_with(open) && s.ends_with(close) {
            return s[open.len()..s.len() - close.len()].trim();
        }
    }
    s
}

fn parse_latex_with_depth(input: &str, depth: usize) -> Option<MathNode> {
    let inner = strip_math_delimiters(input);
    if inner.is_empty() || inner.chars().count() > MAX_TOKENS || depth >= MAX_DEPTH {
        return None;
    }
    let mut storage: Vec<char> = Vec::with_capacity(inner.len());
    let mut parser = LatexParser::new(inner, &mut storage);
    parser.depth = depth;
    let res = parser.parse()?;
    parser.skip_ws();
    // Chặn kết quả cụt: còn ký tự chưa phân tích (vd. `x^2 } y + 1`) ⇒ trả None.
    if parser.pos < parser.input.len() {
        return None;
    }
    Some(res)
}

/// Parse LaTeX string into AST
pub fn parse_latex(input: &str) -> Option<MathNode> {
    parse_latex_with_depth(input, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_simple_number() {
        let ast = parse_latex("42").unwrap();
        assert_eq!(ast, MathNode::Num("42".into()));
    }

    #[test]
    fn parse_identifier() {
        let ast = parse_latex("x").unwrap();
        assert_eq!(ast, MathNode::Ident("x".into()));
    }

    #[test]
    fn parse_frac() {
        let ast = parse_latex("\\frac{a}{b}").unwrap();
        match ast {
            MathNode::Frac(n, d) => {
                assert_eq!(*n, MathNode::Ident("a".into()));
                assert_eq!(*d, MathNode::Ident("b".into()));
            }
            _ => panic!("expected Frac"),
        }
    }

    #[test]
    fn parse_sqrt() {
        let ast = parse_latex("\\sqrt{x}").unwrap();
        match ast {
            MathNode::Sqrt(inner) => assert_eq!(*inner, MathNode::Ident("x".into())),
            _ => panic!("expected Sqrt"),
        }
    }

    #[test]
    fn parse_text() {
        let ast = parse_latex("\\text{hello}").unwrap();
        assert_eq!(ast, MathNode::Text("hello".into()));
    }

    #[test]
    fn parse_sequence() {
        let ast = parse_latex("a + b").unwrap();
        match ast {
            MathNode::Seq(nodes) => assert_eq!(nodes.len(), 3),
            _ => panic!("expected Seq"),
        }
    }

    #[test]
    fn malformed_input_no_panic() {
        assert!(parse_latex("").is_none());
        assert!(parse_latex("\\frac{").is_none());
        assert!(parse_latex(&"{".repeat(100)).is_none()); // depth cap
        let huge = "x".repeat(5000);
        assert!(parse_latex(&huge).is_none()); // token cap
    }

    #[test]
    fn nested_braces() {
        let ast = parse_latex("{{x}}").unwrap();
        match ast {
            MathNode::Group(inner) => match *inner {
                MathNode::Group(x) => assert_eq!(*x, MathNode::Ident("x".into())),
                _ => panic!("expected nested group"),
            },
            _ => panic!("expected group"),
        }
    }
}
