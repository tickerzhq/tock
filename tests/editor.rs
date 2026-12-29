//! The VS Code grammar knows every word the compiler knows.

mod common;

use common::root;
use serde_json::Value;

fn json(path: &str) -> Value {
    let p = root().join(path);
    let s = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    serde_json::from_str(&s).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// The `match` regex of the pattern named `scope`, anywhere in the grammar.
fn pattern(v: &Value, scope: &str) -> Option<String> {
    match v {
        Value::Object(m) => {
            if m.get("name").and_then(Value::as_str) == Some(scope) {
                if let Some(s) = m.get("match").and_then(Value::as_str) {
                    return Some(s.to_string());
                }
            }
            m.values().find_map(|x| pattern(x, scope))
        }
        Value::Array(a) => a.iter().find_map(|x| pattern(x, scope)),
        _ => None,
    }
}

#[test]
fn the_grammar_knows_every_word_and_no_old_one() {
    let raw = std::fs::read_to_string(root().join("editors/vscode/syntaxes/tock.tmLanguage.json")).unwrap();
    assert_eq!(
        json("editors/vscode/syntaxes/tock.tmLanguage.json")["scopeName"],
        "source.tock"
    );
    let words: Vec<&str> = raw.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').collect();
    let more = [
        "caller",
        "payer",
        "admin",
        "signer",
        "recipient",
        "public",
        "resize",
        "Bps",
        "row_limit",
        "vintage",
        "first_published",
        "as_of",
    ];
    for word in tock::dialect::WORDS.iter().map(|(w, _)| *w).chain(more) {
        assert!(words.contains(&word), "the grammar doesn't know `{word}`");
    }
    for (old, _, _) in tock::old::WORDS {
        assert!(!words.contains(&old), "the grammar still knows the old word `{old}`");
    }
    // a banned move is not a thing the language has any more
    assert!(pattern(
        &json("editors/vscode/syntaxes/tock.tmLanguage.json"),
        "invalid.illegal.banned-move.tock"
    )
    .is_none());
}

#[test]
fn extension_wires_up_shi_files() {
    let p = json("editors/vscode/package.json");
    let lang = &p["contributes"]["languages"][0];
    assert_eq!(lang["id"], "tock");
    assert_eq!(lang["extensions"][0], ".tock");
    let grammar = &p["contributes"]["grammars"][0];
    assert_eq!(grammar["scopeName"], "source.tock");
    assert!(root()
        .join("editors/vscode")
        .join(grammar["path"].as_str().unwrap())
        .is_file());
    json("editors/vscode/language-configuration.json");
    let attrs = std::fs::read_to_string(root().join(".gitattributes")).unwrap();
    assert!(attrs.contains("*.tock linguist-language=Rust"));
}
