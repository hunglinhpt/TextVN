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
    /// Matrix / table
    Matrix(Vec<Vec<MathNode>>),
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

    /// Parse a full expression into a Seq
    pub fn parse(&mut self) -> Option<MathNode> {
        self.skip_ws();
        let mut nodes = Vec::new();
        while self.pos < self.input.len() {
            if self.token_count > MAX_TOKENS || self.depth > MAX_DEPTH {
                return None;
            }
            match self.parse_postfix() {
                Some(n) => nodes.push(n),
                None => break,
            }
            self.skip_ws();
        }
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
        let mut base = self.parse_atom()?;
        let mut sub: Option<MathNode> = None;
        let mut sup: Option<MathNode> = None;
        loop {
            self.skip_ws();
            match self.peek() {
                Some('^') if sup.is_none() => {
                    self.next();
                    sup = Some(self.parse_script_arg()?);
                }
                Some('_') if sub.is_none() => {
                    self.next();
                    sub = Some(self.parse_script_arg()?);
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
        Some(base)
    }

    /// Đối số sau `^` / `_`: một nhóm `{...}` hoặc đúng một nguyên tử đơn (`x^2`, `x^n`, `x^\alpha`).
    fn parse_script_arg(&mut self) -> Option<MathNode> {
        self.skip_ws();
        match self.peek()? {
            '{' => self.parse_braced(),
            '\\' => self.parse_command(),
            '0'..='9' => {
                let c = self.next()?;
                Some(MathNode::Num(c.to_string()))
            }
            'a'..='z' | 'A'..='Z' => {
                let c = self.next()?;
                Some(MathNode::Ident(c.to_string()))
            }
            '}' => None,
            _ => {
                let c = self.next()?;
                Some(MathNode::Op(c.to_string()))
            }
        }
    }

    fn parse_atom(&mut self) -> Option<MathNode> {
        self.skip_ws();
        let c = self.peek()?;

        match c {
            '\\' => self.parse_command(),
            '{' => {
                self.next();
                self.depth += 1;
                if self.depth > MAX_DEPTH {
                    return None;
                }
                let inner = self.parse()?;
                if self.peek() == Some('}') {
                    self.next();
                }
                self.depth -= 1;
                Some(MathNode::Group(Box::new(inner)))
            }
            // E57: `}` là KÝ TỰ KẾT THÚC của nhóm đang mở — dừng atom (không nuốt
            // thành Op). Trước đây `rac{a}{b}` cho `Seq([Ident(a), Op("}")])`
            // vì parse() bên trong nuốt `}` như Op → Frac/Sqrt/nested braces vỡ.
            '}' => None,
            '^' => {
                self.next();
                // handled by caller as postfix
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
        }
    }

    fn parse_command(&mut self) -> Option<MathNode> {
        self.next(); // consume backslash
        let start = self.pos;
        while matches!(self.peek(), Some('a'..='z') | Some('A'..='Z')) {
            self.next();
        }
        if start == self.pos {
            // Non-letter command like \{ \} \\ etc
            let c = self.next()?;
            return Some(MathNode::Op(c.to_string()));
        }
        let cmd: String = self.input[start..self.pos].iter().collect();

        match cmd.as_str() {
            "frac" => {
                let num = self.parse_braced()?;
                let den = self.parse_braced()?;
                Some(MathNode::Frac(Box::new(num), Box::new(den)))
            }
            "sqrt" => {
                // Optional [n] then {x}
                if self.peek() == Some('[') {
                    self.next();
                    let idx = self.parse_until(']')?;
                    if self.peek() == Some(']') {
                        self.next();
                    }
                    let x = self.parse_braced()?;
                    Some(MathNode::Root(Box::new(idx), Box::new(x)))
                } else {
                    let x = self.parse_braced()?;
                    Some(MathNode::Sqrt(Box::new(x)))
                }
            }
            "text" | "textrm" | "mbox" | "textbf" => {
                let content = self.parse_braced()?;
                if let MathNode::Group(inner) = content {
                    // Extract text content
                    Some(MathNode::Text(extract_text(&inner)))
                } else {
                    Some(MathNode::Text(extract_text(&content)))
                }
            }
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
                // Giữ ngoặc sau `\left`/`\right` (bỏ dấu `.` vô hình).
                self.skip_ws();
                if self.peek() == Some('.') {
                    self.next();
                    return self.parse_atom();
                }
                self.parse_atom()
            }
            _ => {
                // Unknown command — giữ dạng `\cmd` để `to_latex` khôi phục nguyên vẹn,
                // còn `to_unicode` / `to_mathml` / `to_typst` tra bảng ký hiệu.
                Some(MathNode::Ident(format!("\\{}", cmd)))
            }
        }
    }

    /// Phân tích `\begin{matrix|pmatrix|bmatrix|vmatrix|cases} ... \end{...}` → `MathNode::Matrix`.
    fn parse_begin_env(&mut self) -> Option<MathNode> {
        let env_node = self.parse_braced()?;
        let env_name = extract_text(&env_node);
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
                    cells.push(parse_latex(cell)?);
                }
            }
            rows.push(cells);
        }
        if rows.is_empty() {
            return None;
        }
        Some(MathNode::Matrix(rows))
    }

    fn parse_braced(&mut self) -> Option<MathNode> {
        self.skip_ws();
        if self.peek() == Some('{') {
            self.next();
            self.depth += 1;
            if self.depth > MAX_DEPTH {
                return None;
            }
            let inner = self.parse()?;
            if self.peek() == Some('}') {
                self.next();
            }
            self.depth -= 1;
            Some(inner)
        } else {
            self.parse_atom()
        }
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

fn extract_text(node: &MathNode) -> String {
    match node {
        MathNode::Ident(s) => s.clone(),
        MathNode::Num(s) => s.clone(),
        MathNode::Seq(nodes) => nodes.iter().map(extract_text).collect(),
        MathNode::Group(inner) => extract_text(inner),
        _ => String::new(),
    }
}

/// Gỡ cặp dấu bọc ngoài (`$$...$$`, `$...$`, `\[...\]`, `\(...\)`) nếu có.
fn strip_math_delimiters(input: &str) -> &str {
    let s = input.trim();
    for (open, close) in [("$$", "$$"), ("\\[", "\\]"), ("\\(", "\\)"), ("$", "$")] {
        if s.len() > open.len() + close.len() && s.starts_with(open) && s.ends_with(close) {
            return s[open.len()..s.len() - close.len()].trim();
        }
    }
    s
}

/// Parse LaTeX string into AST
pub fn parse_latex(input: &str) -> Option<MathNode> {
    let inner = strip_math_delimiters(input);
    if inner.is_empty() || inner.chars().count() > MAX_TOKENS {
        return None;
    }
    let mut storage: Vec<char> = Vec::with_capacity(inner.len());
    let mut parser = LatexParser::new(inner, &mut storage);
    parser.parse()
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
