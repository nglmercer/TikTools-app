//! A tiny expression grammar for widget templates.
//!
//! Plain templates may only read the props the host passes in (and
//! `v-for` aliases): no calls, no assignment and no free identifiers —
//! every path root must be in the allowed set, member access is plain
//! identifiers or literal indexes, and operators are the small set a
//! template needs for conditions, class toggles and string
//! concatenation. Scripted templates (`validate_expression_calls` with
//! calls enabled, and `validate_handler`) additionally accept calls and
//! handler code whose roots are script-defined names.

use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Ident(String),
    Number,
    Text,
    Punct(&'static str),
}

const LITERALS: &[&str] = &["true", "false", "null", "undefined"];

fn lex(input: &str) -> Result<Vec<Token>, String> {
    let bytes = input.as_bytes();
    let mut tokens = Vec::new();
    let mut cursor = 0;
    while cursor < bytes.len() {
        let byte = bytes[cursor];
        if byte.is_ascii_whitespace() {
            cursor += 1;
            continue;
        }
        if byte.is_ascii_alphabetic() || byte == b'_' || byte == b'$' {
            let start = cursor;
            while cursor < bytes.len()
                && (bytes[cursor].is_ascii_alphanumeric()
                    || bytes[cursor] == b'_'
                    || bytes[cursor] == b'$')
            {
                cursor += 1;
            }
            tokens.push(Token::Ident(input[start..cursor].to_owned()));
            continue;
        }
        if byte.is_ascii_digit() {
            while cursor < bytes.len() && (bytes[cursor].is_ascii_digit() || bytes[cursor] == b'.')
            {
                cursor += 1;
            }
            tokens.push(Token::Number);
            continue;
        }
        if byte == b'\'' || byte == b'"' {
            let quote = byte;
            cursor += 1;
            let mut closed = false;
            while cursor < bytes.len() {
                match bytes[cursor] {
                    b'\\' => cursor += 2,
                    value if value == quote => {
                        cursor += 1;
                        closed = true;
                        break;
                    }
                    _ => cursor += 1,
                }
            }
            if !closed {
                return Err("unterminated string literal".to_owned());
            }
            tokens.push(Token::Text);
            continue;
        }
        let rest = &input[cursor..];
        let punct = [
            "===", "!==", "==", "!=", ">=", "<=", "=>", "&&", "||", "?", ":", ".", ",", "(", ")",
            "[", "]", "+", "-", "*", "/", "%", "!", ">", "<",
        ]
        .into_iter()
        .find(|candidate| rest.starts_with(candidate));
        match punct {
            Some(value) => {
                tokens.push(Token::Punct(value));
                cursor += value.len();
            }
            None => {
                return Err(format!(
                    "unexpected character `{}`",
                    rest.chars().next().unwrap_or('?')
                ))
            }
        }
    }
    Ok(tokens)
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    allowed: &'a HashSet<String>,
    allow_calls: bool,
}

impl Parser<'_> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn eat(&mut self, punct: &str) -> bool {
        if matches!(self.peek(), Some(Token::Punct(value)) if *value == punct) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, punct: &str) -> Result<(), String> {
        if self.eat(punct) {
            Ok(())
        } else {
            Err(format!("expected `{punct}`"))
        }
    }

    fn ternary(&mut self) -> Result<(), String> {
        self.or()?;
        if self.eat("?") {
            self.ternary()?;
            self.expect(":")?;
            self.ternary()?;
        }
        Ok(())
    }

    fn or(&mut self) -> Result<(), String> {
        self.and()?;
        while self.eat("||") {
            self.and()?;
        }
        Ok(())
    }

    fn and(&mut self) -> Result<(), String> {
        self.compare()?;
        while self.eat("&&") {
            self.compare()?;
        }
        Ok(())
    }

    fn compare(&mut self) -> Result<(), String> {
        self.add()?;
        for op in ["==", "!=", "===", "!==", ">=", "<=", ">", "<"] {
            if self.eat(op) {
                self.add()?;
                break;
            }
        }
        Ok(())
    }

    fn add(&mut self) -> Result<(), String> {
        self.mul()?;
        while self.eat("+") || self.eat("-") {
            self.mul()?;
        }
        Ok(())
    }

    fn mul(&mut self) -> Result<(), String> {
        self.unary()?;
        while self.eat("*") || self.eat("/") || self.eat("%") {
            self.unary()?;
        }
        Ok(())
    }

    fn unary(&mut self) -> Result<(), String> {
        if self.eat("!") || self.eat("-") || self.eat("+") {
            self.unary()
        } else {
            self.primary()
        }
    }

    fn primary(&mut self) -> Result<(), String> {
        match self.peek().cloned() {
            Some(Token::Number | Token::Text) => {
                self.pos += 1;
                Ok(())
            }
            Some(Token::Punct("(")) => {
                self.pos += 1;
                self.ternary()?;
                self.expect(")")
            }
            Some(Token::Ident(name)) => {
                self.pos += 1;
                if !LITERALS.contains(&name.as_str()) && !self.allowed.contains(&name) {
                    return Err(format!("`{name}` is not an available prop"));
                }
                self.path_tail()
            }
            _ => Err("expected a value".to_owned()),
        }
    }

    fn path_tail(&mut self) -> Result<(), String> {
        loop {
            if self.eat(".") {
                match self.peek().cloned() {
                    Some(Token::Ident(member)) => {
                        self.pos += 1;
                        if matches!(member.as_str(), "__proto__" | "constructor" | "prototype") {
                            return Err(format!("member `{member}` is not allowed"));
                        }
                    }
                    _ => return Err("expected a property name after `.`".to_owned()),
                }
            } else if self.eat("[") {
                match self.peek() {
                    Some(Token::Number | Token::Text) => self.pos += 1,
                    _ => return Err("only literal indexes are allowed".to_owned()),
                }
                self.expect("]")?;
            } else if matches!(self.peek(), Some(Token::Punct("("))) {
                if !self.allow_calls {
                    return Err("function calls are not allowed in widget templates".to_owned());
                }
                self.pos += 1;
                if !self.eat(")") {
                    loop {
                        self.ternary()?;
                        if self.eat(",") {
                            continue;
                        }
                        self.expect(")")?;
                        break;
                    }
                }
            } else {
                return Ok(());
            }
        }
    }
}

/// Validates one template expression against the allowed roots, with
/// calls permitted when scripted
/// templates define their own helpers. The callee root must still be in
/// the allowed set (checked in `primary`), so calls on unknown names and
/// on behavior props' methods like `name.toUpperCase()` fail at their
/// root only when the root itself is unavailable.
pub fn validate_expression_calls(
    input: &str,
    allowed: &HashSet<String>,
    allow_calls: bool,
) -> Result<(), String> {
    let tokens = lex(input)?;
    if tokens.is_empty() {
        return Err("empty expression".to_owned());
    }
    let mut parser = Parser {
        tokens: &tokens,
        pos: 0,
        allowed,
        allow_calls,
    };
    parser.ternary()?;
    if parser.pos != tokens.len() {
        return Err("unexpected trailing tokens in expression".to_owned());
    }
    Ok(())
}

/// Validates an event-handler expression (`@click="…"`) for scripted
/// templates. Handlers are real code — calls, assignments and arrows are
/// expected — so instead of the expression grammar this only collects
/// identifier roots and requires each to be an allowed name, an arrow
/// parameter, `$event`, or a literal. Member names (after `.`) and
/// object-literal keys are not roots.
pub fn validate_handler(input: &str, allowed: &HashSet<String>) -> Result<(), String> {
    let tokens = lex(input)?;
    if tokens.is_empty() {
        return Err("empty handler expression".to_owned());
    }
    let mut allowed: HashSet<String> = allowed.clone();
    allowed.insert("$event".to_owned());
    // Arrow parameters (`e => …`, `(a, b) => …`) introduce their own names.
    for (index, token) in tokens.iter().enumerate() {
        if !matches!(token, Token::Punct("=>")) {
            continue;
        }
        let mut cursor = index;
        while cursor > 0 {
            cursor -= 1;
            match &tokens[cursor] {
                Token::Ident(name) => {
                    allowed.insert(name.clone());
                    break;
                }
                Token::Punct("(") => break,
                Token::Punct(",") => continue,
                _ => break,
            }
        }
    }
    for (index, token) in tokens.iter().enumerate() {
        let Token::Ident(name) = token else { continue };
        if LITERALS.contains(&name.as_str()) {
            continue;
        }
        let previous = index.checked_sub(1).and_then(|index| tokens.get(index));
        if matches!(previous, Some(Token::Punct("."))) {
            continue;
        }
        let next = tokens.get(index + 1);
        let object_key = matches!(next, Some(Token::Punct(":")))
            && matches!(previous, None | Some(Token::Punct("{") | Token::Punct(",")));
        if object_key {
            continue;
        }
        if !allowed.contains(name) {
            return Err(format!(
                "`{name}` is not an available prop or script binding"
            ));
        }
    }
    Ok(())
}

/// Parses a `v-for` expression, returning the loop aliases it introduces.
pub fn parse_v_for(input: &str) -> Result<(Vec<String>, String), String> {
    let (aliases, source) = input
        .split_once(" in ")
        .or_else(|| input.split_once(" of "))
        .ok_or_else(|| "v-for must look like `item in rows`".to_owned())?;
    let aliases: Vec<String> = aliases
        .trim()
        .trim_start_matches('(')
        .trim_end_matches(')')
        .split(',')
        .map(|part| part.trim().to_owned())
        .filter(|part| !part.is_empty())
        .collect();
    if aliases.is_empty() || aliases.iter().any(|alias| !is_identifier(alias)) {
        return Err("invalid v-for alias".to_owned());
    }
    Ok((aliases, source.trim().to_owned()))
}

fn is_identifier(value: &str) -> bool {
    let mut chars = value.chars();
    matches!(chars.next(), Some(first) if first.is_ascii_alphabetic() || first == '_' || first == '$')
        && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '$')
}
