//! What a tock program is called on disk: `name.tock`. `name.shi` is what it was called before 2026-12-29, and still opens.
//!
//! The language an AI redesigned for itself (bench/compiler) has files of the same name and is not this one. It has no types, which
//! is how the two are told apart.

use std::path::Path;

/// The extensions a program may have, the one to write first.
pub const EXTENSIONS: [&str; 2] = ["tock", "shi"];

/// Whether a path is named like a tock program.
pub fn is_program(path: &Path) -> bool {
    path.extension()
        .and_then(|x| x.to_str())
        .is_some_and(|x| EXTENSIONS.contains(&x))
}

/// Whether a text is a program of the experimental language: a function with untyped arguments, or a `let` outside every function.
/// Neither is a program tock checks.
pub fn is_experimental(src: &str) -> bool {
    let mut inside = Inside::default();
    src.lines().any(|line| {
        let outside = inside.depth == 0 && !inside.text && inside.comment == 0;
        inside.line(line);
        outside
            && (line.starts_with("let ")
                || line
                    .strip_prefix("fn ")
                    .and_then(|l| l.split_once('('))
                    .is_some_and(|(_, rest)| {
                        arguments(&uncommented(rest)).is_some_and(|args| !args.trim().is_empty() && !args.contains(':'))
                    }))
    })
}

/// What is between the bracket just opened and the one that closes it: `#[allow(unused)] x: u8` of `#[allow(unused)] x: u8) {`.
/// None when it closes on another line.
fn arguments(rest: &str) -> Option<&str> {
    let (mut open, mut text, mut skip) = (0, false, false);
    for (i, c) in rest.char_indices() {
        match c {
            _ if skip => skip = false,
            '\\' if text => skip = true,
            '"' => text = !text,
            _ if text => {}
            '(' | '[' | '{' => open += 1,
            ')' if open == 0 => return Some(&rest[..i]),
            ')' | ']' | '}' => open -= 1,
            _ => {}
        }
    }
    None
}

/// The rest of a line without the comments in it: `/* nothing */) {` is `) {`.
fn uncommented(line: &str) -> String {
    let (mut out, mut open, mut rest) = (String::new(), 0, line);
    while let Some(c) = rest.chars().next() {
        let two = rest.get(..2).unwrap_or_default();
        let step = match two {
            "//" if open == 0 => break,
            "/*" => {
                open += 1;
                2
            }
            "*/" if open > 0 => {
                open -= 1;
                2
            }
            _ => {
                if open == 0 {
                    out.push(c);
                }
                c.len_utf8()
            }
        };
        rest = &rest[step..];
    }
    out
}

/// How deep in brackets a line starts, and whether in a text or a comment. Both languages are read with the same eyes: `#` begins a
/// comment in one and an attribute in the other, so what follows it on the line counts only after a `[` or a `!`.
#[derive(Default)]
struct Inside {
    depth: usize,
    text: bool,
    /// How many `#` end the text, when it is a raw one: `r##"  "##`.
    raw: Option<usize>,
    /// How many `/*` are open. One can be inside another.
    comment: usize,
}

impl Inside {
    fn line(&mut self, line: &str) {
        let mut rest = line.chars().peekable();
        // the name that ends here, for the `r` of `r"\"`
        let mut name = String::new();
        while let Some(c) = rest.next() {
            let next = rest.peek().copied();
            let before = std::mem::take(&mut name);
            match c {
                '*' if self.comment > 0 && next == Some('/') => {
                    rest.next();
                    self.comment -= 1;
                }
                '/' if !self.text && next == Some('*') => {
                    rest.next();
                    self.comment += 1;
                }
                _ if self.comment > 0 => {}
                '"' if self.text => {
                    let ends = self.raw.unwrap_or(0);
                    if rest.clone().take_while(|c| *c == '#').count() >= ends {
                        rest.by_ref().take(ends).for_each(drop);
                        self.text = false;
                        self.raw = None;
                    }
                }
                '\\' if self.text && self.raw.is_none() => {
                    rest.next();
                }
                _ if self.text => {}
                c if c.is_alphanumeric() || c == '_' => name = before + c.encode_utf8(&mut [0; 4]),
                '"' | '#' if ["r", "br", "cr"].contains(&before.as_str()) => {
                    let more = rest.clone().take_while(|c| *c == '#').count();
                    let hashes = more + usize::from(c == '#');
                    if c == '"' {
                        self.text = true;
                        self.raw = Some(0);
                    } else if rest.clone().nth(more) == Some('"') {
                        rest.by_ref().take(more + 1).for_each(drop);
                        self.text = true;
                        self.raw = Some(hashes);
                    } else if !next.is_some_and(|c| c.is_alphabetic() || c == '_') {
                        return;
                    }
                }
                '"' => self.text = true,
                '/' if next == Some('/') => return,
                '#' if !matches!(next, Some('[' | '!' | '"')) => return,
                '\'' => {
                    // '{' and '"' are characters, 'a is a lifetime
                    let mut ahead = rest.clone();
                    let one = ahead.next();
                    if one != Some('\\') && ahead.next() == Some('\'') {
                        rest = ahead;
                    } else if one == Some('\\') {
                        rest.next();
                        rest.next();
                    }
                }
                '{' | '(' | '[' => self.depth += 1,
                '}' | ')' | ']' => self.depth = self.depth.saturating_sub(1),
                _ => {}
            }
        }
    }
}

/// What to say when a program of the experimental language is given to a command that cannot read it.
pub fn experimental_note(shown: &str) -> String {
    format!("{shown} is written in the experimental language, which this command does not read. Run it with `node bench/compiler/tock.mjs run`, or in a browser at https://tock.tickerz.com/#run")
}

/// Two programs that would write the same `.rs`: `lib.tock` beside a `lib.shi` nobody deleted.
pub fn twin(path: &Path) -> Option<&'static str> {
    let own = path.extension().and_then(|x| x.to_str())?;
    EXTENSIONS
        .into_iter()
        .find(|x| *x != own && path.with_extension(x).is_file())
}
