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
        let outside = inside.depth == 0 && !inside.text && !inside.comment;
        inside.line(line);
        outside
            && (line.starts_with("let ")
                || line
                    .strip_prefix("fn ")
                    .and_then(|l| l.split_once('('))
                    .is_some_and(|(_, rest)| {
                        rest.split_once(')')
                            .is_some_and(|(args, _)| !args.trim().is_empty() && !args.contains(':'))
                    }))
    })
}

/// How deep in `{ }` a line starts, and whether in a text or a comment. Both languages are read with the same eyes: `#` begins a
/// comment in one and an attribute in the other, so what follows it on the line counts only after a `[` or a `!`.
#[derive(Default)]
struct Inside {
    depth: usize,
    text: bool,
    comment: bool,
}

impl Inside {
    fn line(&mut self, line: &str) {
        let mut rest = line.chars().peekable();
        while let Some(c) = rest.next() {
            let next = rest.peek().copied();
            match c {
                '*' if self.comment && next == Some('/') => {
                    rest.next();
                    self.comment = false;
                }
                _ if self.comment => {}
                '\\' if self.text => {
                    rest.next();
                }
                '"' => self.text = !self.text,
                _ if self.text => {}
                '/' if next == Some('/') => return,
                '/' if next == Some('*') => self.comment = true,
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
                '{' => self.depth += 1,
                '}' => self.depth = self.depth.saturating_sub(1),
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
