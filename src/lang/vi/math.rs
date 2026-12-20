//! Bounded, opt-in Vietnamese reading of explicitly marked formulas.
//!
//! This parses notation, never evaluates expressions or executes TeX. Numbers
//! use the same reader as ordinary Vietnamese text. Unsupported input is an
//! error rather than a symbol silently disappearing during normalization.
use super::num2vi::{n2w, n2w_decimal};
use once_cell::sync::Lazy;
use regex::Regex;
use std::{error::Error, fmt};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MathTextError(pub String);

impl fmt::Display for MathTextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl Error for MathTextError {}
type Result<T> = std::result::Result<T, MathTextError>;
fn error(message: &str) -> MathTextError {
    MathTextError(message.into())
}

fn letter(token: &str) -> Option<&'static str> {
    let c = token.chars().next()?;
    if token.len() != 1 || !c.is_ascii_alphabetic() {
        return None;
    }
    Some(
        [
            "a", "bê", "xê", "dê", "e", "ép", "giê", "hát", "i", "giây", "ca", "e lờ", "em mờ",
            "nờ", "o", "pê", "quy", "rờ", "ét", "tê", "u", "vê", "vê kép", "ích", "i dài", "giét",
        ][(c.to_ascii_lowercase() as u8 - b'a') as usize],
    )
}
fn operator(token: &str) -> Option<&'static str> {
    Some(match token {
        "=" => "bằng",
        "+" => "cộng",
        "-" => "trừ",
        "*" | r"\times" | r"\cdot" => "nhân",
        "/" => "chia",
        "<" => "nhỏ hơn",
        ">" => "lớn hơn",
        r"\le" | r"\leq" => "nhỏ hơn hoặc bằng",
        r"\ge" | r"\geq" => "lớn hơn hoặc bằng",
        r"\ne" | r"\neq" => "khác",
        r"\cap" => "giao",
        r"\cup" => "hợp",
        r"\in" => "thuộc",
        r"\notin" => "không thuộc",
        r"\pm" => "cộng trừ",
        r"\approx" => "xấp xỉ bằng",
        _ => return None,
    })
}
fn unicode(c: char) -> Option<&'static str> {
    Some(match c {
        '≥' => r"\ge",
        '≤' => r"\le",
        '≠' => r"\ne",
        '≈' => r"\approx",
        '×' => r"\times",
        '·' => r"\cdot",
        '∩' => r"\cap",
        '∪' => r"\cup",
        '∈' => r"\in",
        '∉' => r"\notin",
        '±' => r"\pm",
        '−' => "-",
        '∞' => r"\infty",
        '√' => r"\sqrt",
        '∛' => r"\cbrt",
        'α' => r"\alpha",
        'β' => r"\beta",
        'γ' => r"\gamma",
        'θ' => r"\theta",
        'π' => r"\pi",
        '∑' => r"\sum",
        '∫' => r"\int",
        '²' => "^ { 2 }",
        '³' => "^ { 3 }",
        _ => return None,
    })
}
fn name(token: &str) -> Option<&'static str> {
    Some(match token {
        r"\alpha" => "an pha",
        r"\beta" => "bê ta",
        r"\gamma" => "gam ma",
        r"\theta" => "thê ta",
        r"\pi" => "pi",
        r"\infty" => "vô cùng",
        _ => return None,
    })
}
fn function(token: &str) -> Option<&'static str> {
    Some(match token {
        r"\sin" => "sin",
        r"\cos" => "cô sin",
        r"\tan" => "tang",
        r"\log" => "lô ga rít",
        r"\ln" => "lô ga rít tự nhiên",
        _ => return None,
    })
}
fn number(token: &str) -> String {
    if let Some((whole, fractional)) = token.split_once(['.', ',']) {
        format!("{} phẩy {}", n2w(whole), n2w_decimal(fractional))
    } else {
        n2w(token)
    }
}
static GROUPED_DECIMAL: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"[0-9]+(?:\.[0-9]+)+,[0-9]+").unwrap());

// A decimal comma disambiguates Vietnamese grouping from an ordinary decimal dot.
// Canonicalize before expanding radicals or splitting compact interval endpoints.
fn normalize_grouped_decimals(text: &str) -> Result<std::borrow::Cow<'_, str>> {
    let mut output = String::new();
    let mut start = 0;
    for m in GROUPED_DECIMAL.find_iter(text) {
        let (whole, fraction) = m.as_str().split_once(',').unwrap();
        let mut groups = whole.split('.');
        if groups.next().unwrap().len() > 3 || groups.any(|g| g.len() != 3) {
            return Err(error("Invalid thousands grouping; use 1.234,5 or 1234,5"));
        }
        output.push_str(&text[start..m.start()]);
        output.push_str(&whole.replace('.', ""));
        output.push('.');
        output.push_str(fraction);
        start = m.end();
    }
    if start == 0 {
        return Ok(text.into());
    }
    output.push_str(&text[start..]);
    Ok(output.into())
}

static RADICAL: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"([√∛])([A-Za-z]+|[0-9]+(?:[.,][0-9]+)?)").unwrap());
static AMBIGUOUS_COMMAS: Lazy<Regex> = Lazy::new(|| Regex::new(r"[0-9],[0-9]+,[0-9]").unwrap());
static TOKEN: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"\\[A-Za-z]+|\\[,;! ]|[0-9]+(?:[.,][0-9]+)?|[^\s]").unwrap());
struct Parser {
    tokens: Vec<String>,
    pos: usize,
    depth: usize,
}
impl Parser {
    fn new(expression: &str) -> Result<Self> {
        if expression.trim().is_empty() || expression.chars().count() > 4096 {
            return Err(error("Math expressions must contain 1–4096 characters"));
        }
        if AMBIGUOUS_COMMAS.is_match(expression) {
            return Err(error("Use a semicolon between decimal endpoints"));
        }
        let expression = normalize_grouped_decimals(expression)?;
        let expression = RADICAL.replace_all(&expression, |c: &regex::Captures<'_>| {
            format!(
                "{}{{{}}}",
                if &c[1] == "∛" {
                    r"\sqrt[3]"
                } else {
                    r"\sqrt"
                },
                &c[2]
            )
        });
        let mut expanded = String::new();
        for c in expression.chars() {
            if let Some(replacement) = unicode(c) {
                expanded.push(' ');
                expanded.push_str(replacement);
                expanded.push(' ');
            } else {
                expanded.push(c);
            }
        }
        let tokens: Vec<String> = TOKEN
            .find_iter(&expanded)
            .map(|m| m.as_str())
            .filter(|t| {
                !matches!(
                    *t,
                    r"\," | r"\;" | r"\!" | "\\ " | r"\quad" | r"\qquad" | r"\left" | r"\right"
                )
            })
            .map(str::to_owned)
            .collect();
        if tokens.len() > 2048 {
            return Err(error("Math expression exceeds 2048 tokens"));
        }
        Ok(Self {
            tokens,
            pos: 0,
            depth: 0,
        })
    }
    fn peek(&self) -> Option<&str> {
        self.tokens.get(self.pos).map(String::as_str)
    }
    fn take(&mut self) -> Result<String> {
        let token = self
            .peek()
            .ok_or_else(|| error("Incomplete mathematical expression"))?
            .to_owned();
        self.pos += 1;
        Ok(token)
    }
    fn expect(&mut self, token: &str) -> Result<()> {
        if self.take()? == token {
            Ok(())
        } else {
            Err(error("Mismatched mathematical delimiter"))
        }
    }
    fn enter(&mut self) -> Result<()> {
        self.depth += 1;
        if self.depth > 32 {
            Err(error("Math nesting exceeds 32 levels"))
        } else {
            Ok(())
        }
    }
    fn argument(&mut self) -> Result<String> {
        if self.peek() == Some("{") {
            self.take()?;
            let result = self.expression(&["}"], false)?;
            self.expect("}")?;
            return Ok(result);
        }
        if self
            .peek()
            .is_some_and(|t| t.starts_with(|c: char| c.is_ascii_digit()) && t.len() > 1)
        {
            return Err(error(
                "Use braces around a multi-digit argument, e.g. x^{12}",
            ));
        }
        self.atom()
    }
    fn expression(&mut self, stops: &[&str], differential: bool) -> Result<String> {
        self.enter()?;
        let mut parts = vec![self.factor()?];
        while let Some(token) = self.peek() {
            if stops.contains(&token) || (differential && self.at_differential(stops)) {
                break;
            }
            if let Some(op) = operator(token) {
                self.take()?;
                parts.push(op.to_string());
            } else if token == "," {
                self.take()?;
                parts.push(",".into());
            }
            // Adjacent factors are implicit multiplication: 2x -> hai ích.
            parts.push(self.factor()?);
        }
        self.depth -= 1;
        Ok(parts.join(" ").replace(" ,", ","))
    }
    fn at_differential(&self, stops: &[&str]) -> bool {
        let rest = &self.tokens[self.pos..];
        rest.len() >= 2
            && rest[0] == "d"
            && letter(&rest[1]).is_some()
            && (rest.len() == 2 || stops.contains(&rest[2].as_str()))
    }
    fn factor(&mut self) -> Result<String> {
        let mut base = self.atom()?;
        let mut exponent = false;
        let mut subscript = false;
        while matches!(self.peek(), Some("^" | "_")) {
            let op = self.take()?;
            let seen = if op == "^" {
                &mut exponent
            } else {
                &mut subscript
            };
            if *seen {
                return Err(error(
                    "Repeated subscript or exponent requires explicit grouping",
                ));
            }
            *seen = true;
            let start = self.pos;
            let mut value = self.argument()?;
            if self.pos - start > 3 {
                value = format!("mở ngoặc {value} đóng ngoặc");
            }
            if op == "_" {
                base.push_str(&format!(" chỉ số {value}"));
            } else if value == "hai" {
                base.push_str(" bình phương");
            } else if value == "ba" {
                base.push_str(" lập phương");
            } else {
                base.push_str(&format!(" mũ {value}"));
            }
        }
        if self.peek() == Some("!") {
            self.take()?;
            base.push_str(" giai thừa");
        }
        Ok(base)
    }
    fn atom(&mut self) -> Result<String> {
        self.enter()?;
        let result = self.atom_inner();
        self.depth -= 1;
        result
    }
    fn atom_inner(&mut self) -> Result<String> {
        let token = self.take()?;
        if matches!(token.as_str(), "+" | "-" | r"\pm") {
            let sign = match token.as_str() {
                "+" => "dương",
                "-" => "âm",
                _ => "cộng trừ",
            };
            return Ok(format!("{sign} {}", self.factor()?));
        }
        if let Some(name) = letter(&token) {
            if matches!(token.as_str(), "f" | "g" | "h") && self.peek() == Some("(") {
                self.take()?;
                let value = self.expression(&[")"], false)?;
                self.expect(")")?;
                return Ok(format!("{name} của mở ngoặc {value} đóng ngoặc"));
            }
            return Ok(name.into());
        }
        if token.starts_with(|c: char| c.is_ascii_digit()) {
            return Ok(number(&token));
        }
        if let Some(name) = name(&token) {
            return Ok(name.into());
        }
        if let Some(name) = function(&token) {
            return self.read_function(name, &token);
        }
        match token.as_str() {
            r"\frac" => {
                let numerator = self.argument()?;
                let denominator = self.argument()?;
                Ok(format!(
                    "phân số, tử là {numerator}, mẫu là {denominator}, hết phân số"
                ))
            }
            r"\sqrt" | r"\cbrt" => {
                let mut degree = if token == r"\cbrt" { "ba" } else { "hai" }.to_owned();
                if self.peek() == Some("[") {
                    self.take()?;
                    degree = self.expression(&["]"], false)?;
                    self.expect("]")?;
                }
                Ok(format!(
                    "căn bậc {degree} của {}, hết căn",
                    self.argument()?
                ))
            }
            r"\sum" | r"\int" => self.large_operator(&token),
            "{" | "(" | "[" => self.group(&token),
            _ => Err(error(&format!("Unsupported mathematical token: {token:?}"))),
        }
    }
    fn read_function(&mut self, name: &str, token: &str) -> Result<String> {
        let mut prefix = name.to_owned();
        if token == r"\log" && self.peek() == Some("_") {
            self.take()?;
            prefix.push_str(&format!(" cơ số {}", self.argument()?));
        }
        // Function powers bind to the function, not its argument: sin^2(x).
        let power = if self.peek() == Some("^") {
            self.take()?;
            Some(self.argument()?)
        } else {
            None
        };
        let start = self.pos;
        let opening = self.peek().map(str::to_owned);
        // An unbraced argument includes its scripts: sin x^2 is sin(x^2),
        // while sin^2 x squares the function result.
        let mut argument = if opening.as_deref() == Some("{") {
            self.argument()?
        } else {
            self.factor()?
        };
        let consumed = self.pos - start;
        if (opening.as_deref() == Some("{") && consumed > 3)
            || (!matches!(opening.as_deref(), Some("{" | "(" | "[")) && consumed > 1)
        {
            argument = format!("mở ngoặc {argument} đóng ngoặc");
        }
        let mut result = format!("{prefix} của {argument}");
        if let Some(power) = power {
            result = format!(
                "mở ngoặc {result} đóng ngoặc {}",
                match power.as_str() {
                    "hai" => "bình phương".to_owned(),
                    "ba" => "lập phương".to_owned(),
                    _ => format!("mũ {power}"),
                }
            );
        }
        Ok(result)
    }
    fn group(&mut self, opening: &str) -> Result<String> {
        let closing = match opening {
            "{" => "}",
            "(" => ")",
            _ => "]",
        };
        if opening != "{" {
            // The opening delimiter was just consumed. A set operator on either
            // side disambiguates x ∈ (0,1) and (0,1) ∪ (2,3) from a standalone
            // decimal like (0,1).
            let i = self.pos + usize::from(matches!(self.peek(), Some("+" | "-")));
            let end = self.tokens.get(i + 1).map(String::as_str);
            let is_set = matches!(
                self.tokens[..self.pos - 1].last().map(String::as_str),
                Some(r"\in" | r"\notin" | r"\cup" | r"\cap")
            ) || matches!(
                self.tokens.get(i + 2).map(String::as_str),
                Some(r"\cup" | r"\cap")
            );
            if end == Some("]") || ((opening == "[" || is_set) && end == Some(")")) {
                if let Some((a, b)) = self.tokens[i].split_once(',') {
                    let endpoints = [a.to_owned(), ";".to_owned(), b.to_owned()];
                    self.tokens.splice(i..=i, endpoints);
                }
            }
            let left = self.expression(&[",", ";", ")", "]"], false)?;
            if matches!(self.peek(), Some("," | ";")) {
                self.take()?;
                let right = self.expression(&[")", "]", ",", ";"], false)?;
                let end = self.take()?;
                return Ok(match (opening, end.as_str()) {
                    ("[", "]") => format!("đoạn từ {left} đến {right}"),
                    ("(", ")") => format!("khoảng từ {left} đến {right}"),
                    ("[", ")") => format!("nửa khoảng từ {left} đến {right}, đóng bên trái"),
                    ("(", "]") => format!("nửa khoảng từ {left} đến {right}, đóng bên phải"),
                    _ => return Err(error("Unclosed interval")),
                });
            }
            self.expect(closing)?;
            return Ok(format!("mở ngoặc {left} đóng ngoặc"));
        }
        let inside = self.expression(&[closing], false)?;
        self.expect(closing)?;
        Ok(format!("mở ngoặc {inside} đóng ngoặc"))
    }
    fn large_operator(&mut self, token: &str) -> Result<String> {
        let mut lower = None;
        let mut upper = None;
        while matches!(self.peek(), Some("_" | "^")) {
            let op = self.take()?;
            let value = self.argument()?;
            let slot = if op == "_" { &mut lower } else { &mut upper };
            if slot.replace(value).is_some() {
                return Err(error("Repeated operator bound"));
            }
        }
        let mut prefix = if token == r"\sum" {
            "tổng"
        } else {
            "tích phân"
        }
        .to_owned();
        match (lower, upper) {
            (Some(a), Some(b)) => prefix.push_str(&format!(" từ {a} đến {b}")),
            (None, None) => {}
            _ => return Err(error("Provide both lower and upper operator bounds")),
        }
        let stops = ["}", ")", "]"];
        let body = self.expression(&stops, token == r"\int")?;
        if token == r"\sum" {
            return Ok(format!("{prefix} của {body}, hết tổng"));
        }
        if !self.at_differential(&stops) {
            return Err(error(
                "An integral must end with an explicit differential, e.g. dx",
            ));
        }
        self.take()?;
        let variable = self.take()?;
        Ok(format!(
            "{prefix} của {body} theo {}, hết tích phân",
            letter(&variable).unwrap()
        ))
    }
}

/// Read one formula. Commas separate interval endpoints; decimals use a dot.
/// Adjacent factors omit “nhân”; explicit multiplication retains it.
pub fn verbalize_math(expression: &str) -> Result<String> {
    let mut parser = Parser::new(expression)?;
    let result = parser.expression(&[], false)?;
    if parser.peek().is_some() {
        return Err(error("Unconsumed mathematical input"));
    }
    Ok(result)
}

/// Replace only `<math>`, `$`, `$$`, `\(` and `\[` spans, preserving all
/// surrounding text (including emotion cues) verbatim. Call before Markdown
/// stripping or ordinary normalization. An invalid later span rejects the
/// entire input, so callers can validate before emitting speech.
pub fn normalize_math_text(text: &str) -> Result<String> {
    let mut result = String::new();
    let mut pos = 0;
    let delimiters = [
        ("<math>", "</math>"),
        ("$$", "$$"),
        ("$", "$"),
        (r"\(", r"\)"),
        (r"\[", r"\]"),
    ];
    while pos < text.len() {
        let rest = &text[pos..];
        let found = rest.char_indices().find_map(|(i, _)| {
            delimiters
                .iter()
                .find(|(open, _)| {
                    rest[i..].starts_with(open)
                        && !((*open == "$" || *open == "$$")
                            && i > 0
                            && rest.as_bytes()[i - 1] == b'\\')
                })
                .map(|&(open, close)| (i, open, close))
        });
        let Some((index, open, close)) = found else {
            result.push_str(rest);
            break;
        };
        let start = index + open.len();
        let body = &rest[start..];
        let stop = body.find(close);
        if open == "$" {
            let valid_close = stop.is_some_and(|i| {
                !body[..i].ends_with(char::is_whitespace)
                    && !body[i + 1..].starts_with(|c: char| c.is_ascii_digit())
            });
            if body.starts_with(char::is_whitespace)
                || (!valid_close && body.starts_with(|c: char| c.is_ascii_digit()))
            {
                result.push_str(&rest[..start]);
                pos += start;
                continue;
            }
            if !valid_close {
                return Err(error("Unclosed math delimiter: $"));
            }
        }
        let stop =
            stop.ok_or_else(|| error(&format!("Unclosed math delimiter: {open:?}")))? + start;
        result.push_str(&rest[..index]);
        result.push(' ');
        result.push_str(&verbalize_math(&rest[start..stop])?);
        result.push(' ');
        pos += stop + close.len();
    }
    Ok(result)
}
