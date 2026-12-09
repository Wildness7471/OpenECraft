//! The one writer of the JSON files of a split project, so that the same project always
//! gives the same bytes and a change shows as few lines as possible.
//!
//! - One property per line, two spaces of indent per level; a point (`{"x": 1, "y": 2}`)
//!   and a list of numbers stay on one line, a list of anything else has one element per line.
//! - `id` first, then `name`, then `tag`; the other keys in the order they come in
//!   (struct order, maps sorted).
//! - A whole number is written without `.0`.
//! - The `id` of an object is written as `"client.counter"` ([`crate::objectid`]);
//!   [`plain`] turns the text back into the number before a file is read.
//! - Line ends are `\n`, with one at the end of the file.
//!
//! Fields that hold their default are left out by the types (`skip_serializing_if`).

use crate::objectid::{CLIENT_SHIFT, COUNTER_MAX};
use serde::Serialize;
use std::borrow::Cow;

/// Content of a JSON file.
pub(crate) fn file<T: Serialize>(value: &T) -> Result<Vec<u8>, String> {
    let compact = serde_json::to_string(value).map_err(|e| openecraft_i18n::tr_fmt!("The project cannot be written as files: {}", e))?;
    render(&compact, true).map(String::into_bytes)
}

/// The canonical form of JSON text that is canonical or hand written: an id written as text is
/// what it says. In a file of one line ([`plain`] reads its `id` texts as texts) it is a text, and
/// gets the escape when it reads as an id.
pub fn text(json: &str) -> Result<String, String> {
    render(json, !json.trim_end().contains('\n'))
}

/// `typed`: the text comes from a type, so an `id` that is text and reads as an id of an object
/// is a text and gets an escape.
fn render(json: &str, typed: bool) -> Result<String, String> {
    let mut parser = Parser { s: json, at: 0 };
    let node = parser.value()?;
    parser.skip();
    if parser.at != json.len() {
        return Err(parser.fail());
    }
    let mut out = String::with_capacity(json.len() * 2);
    write(&mut out, &node, 0, false, typed);
    out.push('\n');
    Ok(out)
}

/// The bytes of a file with the ids as numbers again (the form the types read); the text may be
/// canonical. A text cannot hold `"id"` followed by a colon, so only keys match. A file of one
/// line is layout 1 (or hand written compact): its `id` texts are texts, never an escape.
pub fn plain(bytes: &[u8]) -> Cow<'_, [u8]> {
    if !bytes.trim_ascii_end().contains(&b'\n') {
        return Cow::Borrowed(bytes);
    }
    const KEY: &[u8] = b"\"id\"";
    let blank = |at: &mut usize| {
        while bytes.get(*at).is_some_and(u8::is_ascii_whitespace) {
            *at += 1;
        }
    };
    let mut out: Option<Vec<u8>> = None;
    let (mut copied, mut from) = (0, 0);
    while let Some(found) = bytes[from..].windows(KEY.len()).position(|w| w == KEY) {
        let mut at = from + found + KEY.len();
        from = at;
        blank(&mut at);
        if bytes.get(at) != Some(&b':') {
            continue;
        }
        at += 1;
        blank(&mut at);
        if bytes.get(at) != Some(&b'"') {
            continue;
        }
        let start = at + 1;
        let Some(len) = bytes[start..].iter().position(|b| *b == b'"') else { break };
        let Some(id) = std::str::from_utf8(&bytes[start..start + len]).ok().and_then(parse_id) else { continue };
        let out = out.get_or_insert_with(|| Vec::with_capacity(bytes.len()));
        out.extend_from_slice(&bytes[copied..at]);
        out.extend_from_slice(id.to_string().as_bytes());
        copied = start + len + 1;
        from = copied;
    }
    match out {
        Some(mut out) => {
            out.extend_from_slice(&bytes[copied..]);
            Cow::Owned(out)
        }
        None => Cow::Borrowed(bytes),
    }
}

/// The id of `client.counter` (numbers without a leading zero).
pub(crate) fn parse_id(text: &str) -> Option<u64> {
    let (client, counter) = text.split_once('.')?;
    let plain = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) && (s == "0" || !s.starts_with('0'));
    if !plain(client) || !plain(counter) {
        return None;
    }
    let (client, counter) = (client.parse::<u16>().ok()?, counter.parse::<u64>().ok()?);
    (counter <= COUNTER_MAX).then(|| (u64::from(client) << CLIENT_SHIFT) | counter)
}

enum Node<'a> {
    Scalar(&'a str),
    List(Vec<Node<'a>>),
    Map(Vec<(&'a str, Node<'a>)>),
}

struct Parser<'a> {
    s: &'a str,
    at: usize,
}

impl<'a> Parser<'a> {
    fn fail(&self) -> String {
        openecraft_i18n::tr_fmt!("Not a valid project file: {}", format!("JSON at byte {}", self.at))
    }

    fn peek(&self) -> Option<u8> {
        self.s.as_bytes().get(self.at).copied()
    }

    fn skip(&mut self) {
        while self.peek().is_some_and(|b| b.is_ascii_whitespace()) {
            self.at += 1;
        }
    }

    fn eat(&mut self, c: u8) -> bool {
        self.skip();
        let found = self.peek() == Some(c);
        self.at += usize::from(found);
        found
    }

    fn string(&mut self) -> Result<&'a str, String> {
        let start = self.at;
        self.at += 1;
        while let Some(b) = self.peek() {
            self.at += 1;
            match b {
                b'\\' => self.at += 1,
                b'"' => return Ok(&self.s[start..self.at]),
                _ => {}
            }
        }
        Err(self.fail())
    }

    fn value(&mut self) -> Result<Node<'a>, String> {
        self.skip();
        match self.peek() {
            Some(b'{') => {
                self.at += 1;
                let mut members = Vec::new();
                if !self.eat(b'}') {
                    loop {
                        self.skip();
                        if self.peek() != Some(b'"') {
                            return Err(self.fail());
                        }
                        let key = self.string()?;
                        if !self.eat(b':') {
                            return Err(self.fail());
                        }
                        members.push((key, self.value()?));
                        if self.eat(b'}') {
                            break;
                        }
                        if !self.eat(b',') {
                            return Err(self.fail());
                        }
                    }
                }
                // id, name and tag lead; the sort is stable
                members.sort_by_key(|(key, _)| match *key {
                    "\"id\"" => 0,
                    "\"name\"" => 1,
                    "\"tag\"" => 2,
                    _ => 3,
                });
                Ok(Node::Map(members))
            }
            Some(b'[') => {
                self.at += 1;
                let mut items = Vec::new();
                if !self.eat(b']') {
                    loop {
                        items.push(self.value()?);
                        if self.eat(b']') {
                            break;
                        }
                        if !self.eat(b',') {
                            return Err(self.fail());
                        }
                    }
                }
                Ok(Node::List(items))
            }
            Some(b'"') => Ok(Node::Scalar(self.string()?)),
            Some(_) => {
                let start = self.at;
                while self.peek().is_some_and(|b| !b",]} \t\r\n".contains(&b)) {
                    self.at += 1;
                }
                if start == self.at {
                    return Err(self.fail());
                }
                Ok(Node::Scalar(&self.s[start..self.at]))
            }
            None => Err(self.fail()),
        }
    }
}

fn is_number(token: &str) -> bool {
    token.as_bytes().first().is_some_and(|b| b.is_ascii_digit() || *b == b'-')
}

/// A scalar: the id of an object as `"client.counter"`, `60.0` as `60`, the rest as it is.
fn scalar(out: &mut String, token: &str, id: bool, typed: bool) {
    if id {
        if !token.is_empty() && token.bytes().all(|b| b.is_ascii_digit()) {
            if let Some(id) = token.parse::<u64>().ok().filter(|id| id >> 63 == 0) {
                out.push_str(&format!("\"{}.{}\"", id >> CLIENT_SHIFT, id & COUNTER_MAX));
                return;
            }
        } else if typed && token.len() >= 2 && token.starts_with('"') && parse_id(&token[1..token.len() - 1]).is_some() {
            // a text that reads as an id: its first digit is escaped so that it stays a text
            out.push_str(&format!("\"\\u{:04x}{}", token.as_bytes()[1], &token[2..]));
            return;
        }
    }
    let whole = token.strip_suffix(".0").filter(|n| *n != "-0" && !n.is_empty() && n.trim_start_matches('-').bytes().all(|b| b.is_ascii_digit()));
    out.push_str(whole.unwrap_or(token));
}

/// A point (`{"x": 1, "y": 2}`) stays on one line.
fn is_point(members: &[(&str, Node)]) -> bool {
    (2..=3).contains(&members.len()) && members.iter().all(|(key, value)| matches!(*key, "\"x\"" | "\"y\"" | "\"z\"") && matches!(value, Node::Scalar(t) if is_number(t)))
}

fn indent(out: &mut String, depth: usize) {
    out.push('\n');
    for _ in 0..depth {
        out.push_str("  ");
    }
}

fn write(out: &mut String, node: &Node, depth: usize, id: bool, typed: bool) {
    match node {
        Node::Scalar(token) => scalar(out, token, id, typed),
        Node::List(items) if items.is_empty() => out.push_str("[]"),
        Node::Map(members) if members.is_empty() => out.push_str("{}"),
        Node::List(items) if items.iter().all(|item| matches!(item, Node::Scalar(t) if is_number(t))) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                write(out, item, depth, false, typed);
            }
            out.push(']');
        }
        Node::List(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                indent(out, depth + 1);
                write(out, item, depth + 1, false, typed);
            }
            indent(out, depth);
            out.push(']');
        }
        Node::Map(members) if is_point(members) => {
            out.push('{');
            for (i, (key, value)) in members.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                out.push_str(key);
                out.push_str(": ");
                write(out, value, depth, false, typed);
            }
            out.push('}');
        }
        Node::Map(members) => {
            out.push('{');
            for (i, (key, value)) in members.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                indent(out, depth + 1);
                out.push_str(key);
                out.push_str(": ");
                write(out, value, depth + 1, *key == "\"id\"", typed);
            }
            indent(out, depth);
            out.push('}');
        }
    }
}

#[cfg(test)]
mod tests;
