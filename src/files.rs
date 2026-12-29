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
/// Neither can stand at the start of a line in a program tock checks.
pub fn is_experimental(src: &str) -> bool {
    src.lines().any(|line| {
        line.starts_with("let ")
            || line
                .strip_prefix("fn ")
                .and_then(|l| l.split_once('('))
                .is_some_and(|(_, rest)| {
                    rest.split_once(')')
                        .is_some_and(|(args, _)| !args.trim().is_empty() && !args.contains(':'))
                })
    })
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
