// SPDX-License-Identifier: GPL-3.0-or-later
//! Bidirectional emitters: Presentation MathML ↔ Clean Unicode ↔ LaTeX ↔ Typst

use crate::ast::MathNode;

/// XML-escape a string for MathML output
fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Convert AST to Presentation MathML (Word/MathType native)
pub fn to_mathml(node: &MathNode, display: bool) -> String {
    let inner = node_to_mathml(node);
    let display_attr = if display { "block" } else { "inline" };
    format!(
        "<math xmlns=\"http://www.w3.org/1998/Math/MathML\" display=\"{}\">{}</math>",
        display_attr, inner
    )
}

fn node_to_mathml(node: &MathNode) -> String {
    match node {
        MathNode::Num(s) => format!("<mn>{}</mn>", xml_escape(s)),
        MathNode::Ident(s) => {
            let resolved = latex_cmd_to_unicode(s).unwrap_or(s.as_str());
            format!("<mi>{}</mi>", xml_escape(resolved))
        }
        MathNode::Op(s) => format!("<mo>{}</mo>", xml_escape(s)),
        MathNode::Group(inner) => format!("<mrow>{}</mrow>", node_to_mathml(inner)),
        MathNode::Frac(n, d) => format!(
            "<mfrac><mrow>{}</mrow><mrow>{}</mrow></mfrac>",
            node_to_mathml(n),
            node_to_mathml(d)
        ),
        MathNode::Sqrt(x) => format!("<msqrt>{}</msqrt>", node_to_mathml(x)),
        MathNode::Root(idx, x) => format!(
            "<mroot>{}<mrow>{}</mrow></mroot>",
            node_to_mathml(x),
            node_to_mathml(idx)
        ),
        MathNode::Sup(b, e) => format!(
            "<msup><mrow>{}</mrow><mrow>{}</mrow></msup>",
            node_to_mathml(b),
            node_to_mathml(e)
        ),
        MathNode::Sub(b, s) => format!(
            "<msub><mrow>{}</mrow><mrow>{}</mrow></msub>",
            node_to_mathml(b),
            node_to_mathml(s)
        ),
        MathNode::SubSup(b, s, e) => format!(
            "<msubsup><mrow>{}</mrow><mrow>{}</mrow><mrow>{}</mrow></msubsup>",
            node_to_mathml(b),
            node_to_mathml(s),
            node_to_mathml(e)
        ),
        MathNode::Under(b, u) => format!(
            "<munder><mrow>{}</mrow><mrow>{}</mrow></munder>",
            node_to_mathml(b),
            node_to_mathml(u)
        ),
        MathNode::Over(b, o) => format!(
            "<mover><mrow>{}</mrow><mrow>{}</mrow></mover>",
            node_to_mathml(b),
            node_to_mathml(o)
        ),
        MathNode::UnderOver(b, u, o) => format!(
            "<munderover><mrow>{}</mrow><mrow>{}</mrow><mrow>{}</mrow></munderover>",
            node_to_mathml(b),
            node_to_mathml(u),
            node_to_mathml(o)
        ),
        MathNode::Matrix(rows) => {
            let trs: Vec<String> = rows
                .iter()
                .map(|row| {
                    let tds: Vec<String> = row
                        .iter()
                        .map(|cell| format!("<mtd>{}</mtd>", node_to_mathml(cell)))
                        .collect();
                    format!("<mtr>{}</mtr>", tds.join(""))
                })
                .collect();
            format!("<mtable>{}</mtable>", trs.join(""))
        }
        MathNode::EnvMatrix { env, rows } => {
            let trs: Vec<String> = rows
                .iter()
                .map(|row| {
                    let tds: Vec<String> = row
                        .iter()
                        .map(|cell| format!("<mtd>{}</mtd>", node_to_mathml(cell)))
                        .collect();
                    format!("<mtr>{}</mtr>", tds.join(""))
                })
                .collect();
            let table = format!("<mtable>{}</mtable>", trs.join(""));
            match env.as_str() {
                "pmatrix" => format!("<mrow><mo>(</mo>{table}<mo>)</mo></mrow>"),
                "bmatrix" => format!("<mrow><mo>[</mo>{table}<mo>]</mo></mrow>"),
                "vmatrix" => format!("<mrow><mo>|</mo>{table}<mo>|</mo></mrow>"),
                "cases" => format!("<mrow><mo>{{</mo>{table}</mrow>"),
                _ => table,
            }
        }
        MathNode::Func(name, args) => {
            if args.len() == 1 {
                let inner = node_to_mathml(&args[0]);
                match name.as_str() {
                    "vec" => {
                        return format!("<mover accent=\"true\">{inner}<mo>&#x2192;</mo></mover>")
                    }
                    "hat" => return format!("<mover accent=\"true\">{inner}<mo>^</mo></mover>"),
                    "bar" | "overline" => {
                        return format!("<mover accent=\"true\">{inner}<mo>&#xAF;</mo></mover>")
                    }
                    "tilde" => return format!("<mover accent=\"true\">{inner}<mo>~</mo></mover>"),
                    "dot" => {
                        return format!("<mover accent=\"true\">{inner}<mo>&#x2D9;</mo></mover>")
                    }
                    "ddot" => {
                        return format!("<mover accent=\"true\">{inner}<mo>&#xA8;</mo></mover>")
                    }
                    "underline" => {
                        return format!("<munder accentunder=\"true\">{inner}<mo>_</mo></munder>")
                    }
                    _ => {}
                }
            }
            let args_str: Vec<String> = args.iter().map(node_to_mathml).collect();
            format!(
                "<mrow><mi>{}</mi><mo>(</mo>{}<mo>)</mo></mrow>",
                xml_escape(name),
                args_str.join("<mo>,</mo>")
            )
        }
        MathNode::Text(s) => format!("<mtext>{}</mtext>", xml_escape(s)),
        MathNode::Seq(nodes) => {
            let inner: Vec<String> = nodes.iter().map(node_to_mathml).collect();
            format!("<mrow>{}</mrow>", inner.join(""))
        }
        MathNode::Chem(s) => format!("<mtext>{}</mtext>", xml_escape(s)),
    }
}

/// Tra lệnh LaTeX (`\alpha`, `\leq`, `\infty`…) sang ký tự Unicode tương ứng.
fn latex_cmd_to_unicode(s: &str) -> Option<&'static str> {
    let cmd = s.strip_prefix('\\')?;
    Some(match cmd {
        "alpha" => "α",
        "beta" => "β",
        "gamma" => "γ",
        "delta" => "δ",
        "epsilon" | "varepsilon" => "ε",
        "zeta" => "ζ",
        "eta" => "η",
        "theta" | "vartheta" => "θ",
        "iota" => "ι",
        "kappa" => "κ",
        "lambda" => "λ",
        "mu" => "µ",
        "nu" => "ν",
        "xi" => "ξ",
        "pi" => "π",
        "rho" => "ρ",
        "sigma" => "σ",
        "tau" => "τ",
        "upsilon" => "υ",
        "phi" | "varphi" => "φ",
        "chi" => "χ",
        "psi" => "ψ",
        "omega" => "ω",
        "Gamma" => "Γ",
        "Delta" => "Δ",
        "Theta" => "Θ",
        "Lambda" => "Λ",
        "Xi" => "Ξ",
        "Pi" => "Π",
        "Sigma" => "Σ",
        "Phi" => "Φ",
        "Psi" => "Ψ",
        "Omega" => "Ω",
        "infty" => "∞",
        "pm" => "±",
        "mp" => "∓",
        "times" => "×",
        "div" => "÷",
        "cdot" => "·",
        "le" | "leq" => "≤",
        "ge" | "geq" => "≥",
        "ne" | "neq" => "≠",
        "approx" => "≈",
        "equiv" => "≡",
        "propto" => "∝",
        "to" | "rightarrow" => "→",
        "leftarrow" => "←",
        "leftrightarrow" => "↔",
        "Rightarrow" => "⇒",
        "Leftarrow" => "⇐",
        "Leftrightarrow" => "⇔",
        "partial" => "∂",
        "nabla" => "∇",
        "forall" => "∀",
        "exists" => "∃",
        "in" => "∈",
        "notin" => "∉",
        "subset" => "⊂",
        "subseteq" => "⊆",
        "cup" => "∪",
        "cap" => "∩",
        "emptyset" | "varnothing" => "∅",
        "land" | "wedge" => "∧",
        "lor" | "vee" => "∨",
        "neg" | "lnot" => "¬",
        "perp" => "⊥",
        "parallel" => "∥",
        "angle" => "∠",
        "degree" => "°",
        _ => return crate::lexicon::lookup_exact(cmd).map(|e| e.unicode),
    })
}

fn map_unicode_sup(c: char) -> Option<char> {
    Some(match c {
        '0' => '⁰',
        '1' => '¹',
        '2' => '²',
        '3' => '³',
        '4' => '⁴',
        '5' => '⁵',
        '6' => '⁶',
        '7' => '⁷',
        '8' => '⁸',
        '9' => '⁹',
        '+' => '⁺',
        '-' => '⁻',
        '=' => '⁼',
        '(' => '⁽',
        ')' => '⁾',
        'a' => 'ᵃ',
        'b' => 'ᵇ',
        'c' => 'ᶜ',
        'd' => 'ᵈ',
        'e' => 'ᵉ',
        'f' => 'ᶠ',
        'g' => 'ᵍ',
        'h' => 'ʰ',
        'i' => 'ⁱ',
        'j' => 'ʲ',
        'k' => 'ᵏ',
        'l' => 'ˡ',
        'm' => 'ᵐ',
        'n' => 'ⁿ',
        'o' => 'ᵒ',
        'p' => 'ᵖ',
        'r' => 'ʳ',
        's' => 'ˢ',
        't' => 'ᵗ',
        'u' => 'ᵘ',
        'v' => 'ᵛ',
        'w' => 'ʷ',
        'x' => 'ˣ',
        'y' => 'ʸ',
        'z' => 'ᶻ',
        _ => return None,
    })
}

fn map_unicode_sub(c: char) -> Option<char> {
    Some(match c {
        '0' => '₀',
        '1' => '₁',
        '2' => '₂',
        '3' => '₃',
        '4' => '₄',
        '5' => '₅',
        '6' => '₆',
        '7' => '₇',
        '8' => '₈',
        '9' => '₉',
        '+' => '₊',
        '-' => '₋',
        '=' => '₌',
        '(' => '₍',
        ')' => '₎',
        'a' => 'ₐ',
        'e' => 'ₑ',
        'h' => 'ₕ',
        'i' => 'ᵢ',
        'j' => 'ⱼ',
        'k' => 'ₖ',
        'l' => 'ₗ',
        'm' => 'ₘ',
        'n' => 'ₙ',
        'o' => 'ₒ',
        'p' => 'ₚ',
        'r' => 'ᵣ',
        's' => 'ₛ',
        't' => 'ₜ',
        'u' => 'ᵤ',
        'v' => 'ᵥ',
        'x' => 'ₓ',
        _ => return None,
    })
}

fn try_unicode_sup(s: &str) -> Option<String> {
    let compact: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.is_empty() {
        return None;
    }
    compact.chars().map(map_unicode_sup).collect()
}

fn try_unicode_sub(s: &str) -> Option<String> {
    let compact: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.is_empty() {
        return None;
    }
    compact.chars().map(map_unicode_sub).collect()
}

/// Biểu thức phức hợp (nhiều phần tử hoặc phân số) cần bọc ngoặc khi làm tử/mẫu/căn/mũ/chỉ số.
fn is_compound(node: &MathNode) -> bool {
    match node {
        MathNode::Seq(nodes) => nodes.len() > 1,
        MathNode::Frac(_, _) => true,
        _ => false,
    }
}

fn to_unicode_grouped(node: &MathNode) -> String {
    if is_compound(node) {
        format!("({})", to_unicode(node))
    } else {
        to_unicode(node)
    }
}

/// Convert AST to clean Unicode math
pub fn to_unicode(node: &MathNode) -> String {
    match node {
        MathNode::Num(s) => s.clone(),
        MathNode::Ident(s) => latex_cmd_to_unicode(s)
            .map(str::to_string)
            .unwrap_or_else(|| s.clone()),
        MathNode::Op(s) => s.clone(),
        MathNode::Group(inner) => format!("({})", to_unicode(inner)),
        MathNode::Frac(n, d) => format!("{}/{}", to_unicode_grouped(n), to_unicode_grouped(d)),
        MathNode::Sqrt(x) => format!("√{}", to_unicode_grouped(x)),
        MathNode::Root(idx, x) => {
            let idx_s = to_unicode(idx);
            let sup = try_unicode_sup(&idx_s).unwrap_or(idx_s);
            format!("{sup}√{}", to_unicode_grouped(x))
        }
        MathNode::Sup(b, e) => {
            let exp = to_unicode(e);
            match try_unicode_sup(&exp) {
                Some(sup) => format!("{}{sup}", to_unicode_grouped(b)),
                None => format!("{}^{}", to_unicode_grouped(b), to_unicode_grouped(e)),
            }
        }
        MathNode::Sub(b, s) => {
            let sub_s = to_unicode(s);
            match try_unicode_sub(&sub_s) {
                Some(sub) => format!("{}{sub}", to_unicode_grouped(b)),
                None => format!("{}_{}", to_unicode_grouped(b), to_unicode_grouped(s)),
            }
        }
        MathNode::SubSup(b, s, e) | MathNode::UnderOver(b, s, e) => {
            let sub_s = to_unicode(s);
            let exp_s = to_unicode(e);
            let sub =
                try_unicode_sub(&sub_s).unwrap_or_else(|| format!("_{}", to_unicode_grouped(s)));
            let sup =
                try_unicode_sup(&exp_s).unwrap_or_else(|| format!("^{}", to_unicode_grouped(e)));
            format!("{}{sub}{sup}", to_unicode_grouped(b))
        }
        MathNode::Under(b, u) => {
            let u_s = to_unicode(u);
            match try_unicode_sub(&u_s) {
                Some(sub) => format!("{}{sub}", to_unicode_grouped(b)),
                None => format!("{}_{}", to_unicode_grouped(b), to_unicode_grouped(u)),
            }
        }
        MathNode::Over(b, o) => {
            let o_s = to_unicode(o);
            match try_unicode_sup(&o_s) {
                Some(sup) => format!("{}{sup}", to_unicode_grouped(b)),
                None => format!("{}^{}", to_unicode_grouped(b), to_unicode_grouped(o)),
            }
        }
        MathNode::Matrix(rows) => {
            let rs: Vec<String> = rows
                .iter()
                .map(|r| r.iter().map(to_unicode).collect::<Vec<_>>().join("  "))
                .collect();
            format!("[{}]", rs.join("; "))
        }
        MathNode::EnvMatrix { env, rows } => {
            let rs: Vec<String> = rows
                .iter()
                .map(|r| r.iter().map(to_unicode).collect::<Vec<_>>().join("  "))
                .collect();
            let inner = rs.join("; ");
            match env.as_str() {
                "pmatrix" => format!("({inner})"),
                "vmatrix" => format!("|{inner}|"),
                "cases" => format!("{{{inner}}}"),
                _ => format!("[{inner}]"),
            }
        }
        MathNode::Func(name, args) => {
            if args.len() == 1 {
                let base = to_unicode(&args[0]);
                let comb = match name.as_str() {
                    "vec" => Some('\u{20D7}'),
                    "hat" => Some('\u{0302}'),
                    "bar" | "overline" => Some('\u{0304}'),
                    "tilde" => Some('\u{0303}'),
                    "dot" => Some('\u{0307}'),
                    "ddot" => Some('\u{0308}'),
                    "underline" => Some('\u{0332}'),
                    _ => None,
                };
                if let Some(mark) = comb {
                    return format!("{base}{mark}");
                }
            }
            let a: Vec<String> = args.iter().map(to_unicode).collect();
            format!("{}({})", name, a.join(", "))
        }
        MathNode::Text(s) => s.clone(),
        MathNode::Seq(nodes) => {
            let mut out = String::new();
            for n in nodes {
                let piece = to_unicode(n);
                if piece.is_empty() {
                    continue;
                }
                if !out.is_empty()
                    && !out.ends_with(char::is_whitespace)
                    && !piece.starts_with(char::is_whitespace)
                {
                    out.push(' ');
                }
                out.push_str(&piece);
            }
            out
        }
        MathNode::Chem(s) => chem_to_unicode(s),
    }
}

/// Convert chemistry notation (H2SO4) to Unicode subscripts (H₂SO₄)
pub fn chem_to_unicode(s: &str) -> String {
    let mut result = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_ascii_uppercase() || c.is_ascii_lowercase() {
            result.push(c);
            // Check for digits following → subscript
            let mut digits = String::new();
            while let Some(&d) = chars.peek() {
                if d.is_ascii_digit() {
                    digits.push(d);
                    chars.next();
                } else {
                    break;
                }
            }
            if !digits.is_empty() {
                for d in digits.chars() {
                    result.push(match d {
                        '0' => '₀',
                        '1' => '₁',
                        '2' => '₂',
                        '3' => '₃',
                        '4' => '₄',
                        '5' => '₅',
                        '6' => '₆',
                        '7' => '₇',
                        '8' => '₈',
                        '9' => '₉',
                        _ => d,
                    });
                }
            }
        } else if c == '^' {
            // Superscript marker
            let mut sup = String::new();
            while let Some(&d) = chars.peek() {
                if d.is_ascii_digit() || d == '+' || d == '-' {
                    sup.push(d);
                    chars.next();
                } else {
                    break;
                }
            }
            for d in sup.chars() {
                result.push(match d {
                    '0' => '⁰',
                    '1' => '¹',
                    '2' => '²',
                    '3' => '³',
                    '4' => '⁴',
                    '5' => '⁵',
                    '6' => '⁶',
                    '7' => '⁷',
                    '8' => '⁸',
                    '9' => '⁹',
                    '+' => '⁺',
                    '-' => '⁻',
                    _ => d,
                });
            }
        } else {
            result.push(c);
        }
    }
    result
}

/// Convert AST to LaTeX
pub fn to_latex(node: &MathNode) -> String {
    match node {
        MathNode::Num(s) => s.clone(),
        MathNode::Ident(s) => s.clone(),
        MathNode::Op(s) => s.clone(),
        MathNode::Group(inner) => format!("{{{}}}", to_latex(inner)),
        MathNode::Frac(n, d) => format!("\\frac{{{}}}{{{}}}", to_latex(n), to_latex(d)),
        MathNode::Sqrt(x) => format!("\\sqrt{{{}}}", to_latex(x)),
        MathNode::Root(idx, x) => format!("\\sqrt[{}]{{{}}}", to_latex(idx), to_latex(x)),
        MathNode::Sup(b, e) => format!("{}^{{{}}}", to_latex(b), to_latex(e)),
        MathNode::Sub(b, s) => format!("{}_{{{}}}", to_latex(b), to_latex(s)),
        MathNode::SubSup(b, s, e) => {
            format!("{}_{{{}}}^{{{}}}", to_latex(b), to_latex(s), to_latex(e))
        }
        MathNode::Under(b, u) => format!("\\underset{{{}}}{{{}}}", to_latex(u), to_latex(b)),
        MathNode::Over(b, o) => format!("\\overset{{{}}}{{{}}}", to_latex(o), to_latex(b)),
        MathNode::UnderOver(b, u, o) => {
            format!(
                "\\underset{{{}}}{{\\overset{{{}}}{{{}}}}}",
                to_latex(u),
                to_latex(o),
                to_latex(b)
            )
        }
        MathNode::Matrix(rows) => {
            let body: Vec<String> = rows
                .iter()
                .map(|r| r.iter().map(to_latex).collect::<Vec<_>>().join(" & "))
                .collect();
            format!("\\begin{{matrix}} {} \\end{{matrix}}", body.join(" \\\\ "))
        }
        MathNode::EnvMatrix { env, rows } => {
            let body: Vec<String> = rows
                .iter()
                .map(|r| r.iter().map(to_latex).collect::<Vec<_>>().join(" & "))
                .collect();
            format!("\\begin{{{env}}} {} \\end{{{env}}}", body.join(" \\\\ "))
        }
        MathNode::Func(name, args) => {
            if args.len() == 1
                && matches!(
                    name.as_str(),
                    "vec" | "hat" | "bar" | "tilde" | "dot" | "ddot" | "overline" | "underline"
                )
            {
                return format!("\\{name}{{{}}}", to_latex(&args[0]));
            }
            let a: Vec<String> = args.iter().map(to_latex).collect();
            format!("\\{}({})", name, a.join(", "))
        }
        MathNode::Text(s) => format!("\\text{{{}}}", s),
        MathNode::Seq(nodes) => nodes.iter().map(to_latex).collect::<Vec<_>>().join(" "),
        MathNode::Chem(s) => s.clone(),
    }
}

/// Convert AST to Typst
pub fn to_typst(node: &MathNode) -> String {
    match node {
        MathNode::Num(s) => s.clone(),
        MathNode::Ident(s) => {
            if let Some(cmd) = s.strip_prefix('\\') {
                match cmd {
                    "infty" => "infinity".to_string(),
                    "le" | "leq" => "<=".to_string(),
                    "ge" | "geq" => ">=".to_string(),
                    "ne" | "neq" => "!=".to_string(),
                    "pm" => "plus.minus".to_string(),
                    "cdot" => "dot".to_string(),
                    "to" | "rightarrow" => "->".to_string(),
                    "leftarrow" => "<-".to_string(),
                    "Rightarrow" => "=>".to_string(),
                    "Leftrightarrow" => "<=>".to_string(),
                    other => other.to_string(),
                }
            } else {
                s.clone()
            }
        }
        MathNode::Op(s) => s.clone(),
        MathNode::Group(inner) => to_typst(inner),
        MathNode::Frac(n, d) => format!("frac({}, {})", to_typst(n), to_typst(d)),
        MathNode::Sqrt(x) => format!("sqrt({})", to_typst(x)),
        MathNode::Root(idx, x) => format!("root({}, {})", to_typst(idx), to_typst(x)),
        MathNode::Sup(b, e) => format!("{}^({})", to_typst(b), to_typst(e)),
        MathNode::Sub(b, s) => format!("{}_{}", to_typst(b), to_typst(s)),
        MathNode::SubSup(b, s, e) => format!("{}_{}^{}", to_typst(b), to_typst(s), to_typst(e)),
        MathNode::Under(b, u) => format!("attach({}, b: {})", to_typst(b), to_typst(u)),
        MathNode::Over(b, o) => format!("attach({}, t: {})", to_typst(b), to_typst(o)),
        MathNode::UnderOver(b, u, o) => {
            format!(
                "attach({}, b: {}, t: {})",
                to_typst(b),
                to_typst(u),
                to_typst(o)
            )
        }
        MathNode::Matrix(rows) => {
            let body: Vec<String> = rows
                .iter()
                .map(|r| r.iter().map(to_typst).collect::<Vec<_>>().join(", "))
                .collect();
            format!("mat({})", body.join("; "))
        }
        MathNode::EnvMatrix { env, rows } => {
            let body: Vec<String> = rows
                .iter()
                .map(|r| r.iter().map(to_typst).collect::<Vec<_>>().join(", "))
                .collect();
            if env == "cases" {
                format!("cases({})", body.join(", "))
            } else {
                format!("mat({})", body.join("; "))
            }
        }
        MathNode::Func(name, args) => {
            if args.len() == 1 {
                let inner = to_typst(&args[0]);
                match name.as_str() {
                    "vec" => return format!("arrow({inner})"),
                    "hat" => return format!("hat({inner})"),
                    "bar" | "overline" => return format!("overline({inner})"),
                    "tilde" => return format!("tilde({inner})"),
                    "dot" => return format!("dot({inner})"),
                    "ddot" => return format!("dot.double({inner})"),
                    "underline" => return format!("underline({inner})"),
                    _ => {}
                }
            }
            let a: Vec<String> = args.iter().map(to_typst).collect();
            format!("{}({})", name, a.join(", "))
        }
        MathNode::Text(s) => format!("[#text[{}]]", s),
        MathNode::Seq(nodes) => nodes.iter().map(to_typst).collect::<Vec<_>>().join(" "),
        MathNode::Chem(s) => s.clone(),
    }
}

/// Compute CF_HTML header with exact UTF-8 byte offsets (MATH-1: sửa lỗi lệch -16 byte cũ).
pub fn cf_html(body: &str) -> String {
    const HTML_START: &str = "<html><body><!--StartFragment-->";
    const HTML_END: &str = "<!--EndFragment--></body></html>";
    // Tính độ dài header THẬT sau khi đã điền đủ 4 mốc 10 chữ số (trước đây đo trên mẫu `{:010}` nên thiếu 16 byte).
    let header_len = format!(
        "Version:0.9\r\nStartHTML:{:010}\r\nEndHTML:{:010}\r\nStartFragment:{:010}\r\nEndFragment:{:010}\r\n",
        0, 0, 0, 0
    )
    .len();

    let start_fragment_offset = header_len + HTML_START.len();
    let end_fragment_offset = start_fragment_offset + body.len();
    let end_html_offset = end_fragment_offset + HTML_END.len();

    format!(
        "Version:0.9\r\nStartHTML:{:010}\r\nEndHTML:{:010}\r\nStartFragment:{:010}\r\nEndFragment:{:010}\r\n{HTML_START}{body}{HTML_END}",
        header_len, end_html_offset, start_fragment_offset, end_fragment_offset
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::parse_latex;

    #[test]
    fn mathml_has_namespace() {
        let ast = parse_latex("x").unwrap();
        let ml = to_mathml(&ast, false);
        assert!(ml.contains("xmlns=\"http://www.w3.org/1998/Math/MathML\""));
        assert!(ml.contains("display=\"inline\""));
    }

    #[test]
    fn mathml_frac() {
        let ast = parse_latex("\\frac{a}{b}").unwrap();
        let ml = to_mathml(&ast, false);
        assert!(ml.contains("<mfrac>"));
        assert!(ml.contains("<mi>a</mi>"));
        assert!(ml.contains("<mi>b</mi>"));
    }

    #[test]
    fn mathml_escapes_xml() {
        let node = MathNode::Text("a < b & c".into());
        let ml = to_mathml(&node, false);
        assert!(ml.contains("a &lt; b &amp; c"));
    }

    #[test]
    fn unicode_frac() {
        let ast = parse_latex("\\frac{1}{2}").unwrap();
        assert_eq!(to_unicode(&ast), "1/2");
    }

    #[test]
    fn chem_to_unicode_subscripts() {
        assert_eq!(chem_to_unicode("H2SO4"), "H₂SO₄");
        assert_eq!(chem_to_unicode("Na2SO4"), "Na₂SO₄");
        assert_eq!(chem_to_unicode("C6H12O6"), "C₆H₁₂O₆");
    }

    #[test]
    fn chem_to_unicode_superscripts() {
        assert_eq!(chem_to_unicode("Fe^3+"), "Fe³⁺");
        assert_eq!(chem_to_unicode("SO4^2-"), "SO₄²⁻");
    }

    #[test]
    fn latex_roundtrip() {
        let ast = parse_latex("\\frac{a}{b}").unwrap();
        let tex = to_latex(&ast);
        assert!(tex.contains("\\frac{a}{b}"));
    }

    #[test]
    fn typst_frac() {
        let ast = parse_latex("\\frac{a}{b}").unwrap();
        assert_eq!(to_typst(&ast), "frac(a, b)");
    }

    #[test]
    fn cf_html_offsets() {
        let body = "<b>test</b>";
        let html = cf_html(body);
        // Verify offsets are present
        assert!(html.contains("StartHTML:"));
        assert!(html.contains("StartFragment:"));
        assert!(html.contains("EndFragment:"));
        assert!(html.contains(body));
    }
}
