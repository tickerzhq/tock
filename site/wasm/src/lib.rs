//! The playground's bridge to the real compiler. Everything returns JSON so the
//! page needs no generated bindings beyond `wasm-bindgen`'s glue.

use wasm_bindgen::prelude::*;

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn diag_json(d: &tock::Diag, src: &str, file: &str) -> String {
    format!(
        "{{\"severity\":{},\"message\":{},\"label\":{},\"line\":{},\"column\":{},\"width\":{},\"code\":{},\"rendered\":{}}}",
        esc(if d.is_error() { "error" } else { "warning" }),
        esc(&d.msg),
        esc(&d.label),
        d.line,
        d.col,
        d.width,
        d.code.map(esc).unwrap_or_else(|| "null".into()),
        esc(&d.render(file, src, false)),
    )
}

/// Transpile `.tock` source. Returns JSON:
/// `{ ok, rust, program, fns: [[name, lines]], diags: [...] }`.
#[wasm_bindgen]
pub fn transpile(src: &str, strip_logs: bool) -> String {
    let file = "lib.tock";
    let opts = tock::Options {
        strip_logs,
        source_name: file.into(),
    };
    output(src, file, tock::transpile(src, &opts))
}

fn output(src: &str, file: &str, result: Result<tock::Output, Vec<tock::Diag>>) -> String {
    match result {
        Ok(out) => {
            let diags: Vec<String> = out.diags.iter().map(|d| diag_json(d, src, file)).collect();
            let fns: Vec<String> = out.fns.iter().map(|(n, l)| format!("[{},{}]", esc(n), l)).collect();
            format!(
                "{{\"ok\":true,\"rust\":{},\"program\":{},\"fns\":[{}],\"diags\":[{}]}}",
                esc(&out.rust),
                out.program.as_deref().map(esc).unwrap_or_else(|| "null".into()),
                fns.join(","),
                diags.join(","),
            )
        }
        Err(diags) => {
            let diags: Vec<String> = diags.iter().map(|d| diag_json(d, src, file)).collect();
            format!(
                "{{\"ok\":false,\"rust\":\"\",\"program\":null,\"fns\":[],\"diags\":[{}]}}",
                diags.join(",")
            )
        }
    }
}

fn table_error(e: &str) -> String {
    format!("{{\"ok\":false,\"error\":{}}}", esc(e))
}

/// Transpile with a dialect table read first. `table` is the JSON of `tock::dialect::Table`. The same JSON as
/// [`transpile`], or `{"ok":false,"error":"..."}` when the table does not parse.
#[wasm_bindgen]
pub fn transpile_with(src: &str, table: &str, strip_logs: bool) -> String {
    let table = match tock::dialect::Table::parse(table) {
        Ok(t) => t,
        Err(e) => return table_error(&e),
    };
    let file = "lib.tock";
    let opts = tock::Options {
        strip_logs,
        source_name: file.into(),
    };
    output(src, file, tock::transpile_with(src, &opts, &table.word_refs()))
}

/// A program in the dialect `table` describes: `{"ok":true,"source":"..."}`, or `{"ok":false,"error":"..."}`.
#[wasm_bindgen]
pub fn rewrite_with(src: &str, table: &str) -> String {
    let rewritten = tock::dialect::Table::parse(table).and_then(|t| tock::dialect::to_dialect(src, &t));
    match rewritten {
        Ok(s) => format!("{{\"ok\":true,\"source\":{}}}", esc(&s)),
        Err(e) => table_error(&e),
    }
}

/// The side conditions: the table's own (`Table::check`) and, when `src` is not empty, that no
/// word of the table is an identifier in `src`. `{"ok":true}` or `{"ok":false,"error":"..."}`.
#[wasm_bindgen]
pub fn table_check(table: &str, src: &str) -> String {
    let checked = tock::dialect::Table::parse(table).and_then(|t| {
        t.check()?;
        if src.is_empty() {
            Ok(())
        } else {
            t.check_program(src)
        }
    });
    match checked {
        Ok(()) => "{\"ok\":true}".into(),
        Err(e) => table_error(&e),
    }
}

/// Check a counting rule file. Returns JSON:
/// `{ ok, ticker, hash, code_hash, text, diags: [...] }`: the plain words and both hashes when it holds,
/// the compiler's diagnostics when it doesn't (SHI009 when the words and the code disagree).
#[wasm_bindgen]
pub fn rule(src: &str, file: &str) -> String {
    match tock::rule::from_source(src) {
        Ok(rules) if rules.len() == 1 => {
            let r = &rules[0];
            format!(
                "{{\"ok\":true,\"ticker\":{},\"hash\":{},\"code_hash\":{},\"text\":{},\"diags\":[]}}",
                esc(&r.ticker),
                esc(&r.hash()),
                esc(&r.code_hash()),
                esc(&tock::rule::text(r, file)),
            )
        }
        Ok(_) => "{\"ok\":false,\"ticker\":null,\"hash\":null,\"code_hash\":null,\"text\":\"\",\"diags\":[]}".into(),
        Err(diags) => {
            let diags: Vec<String> = diags.iter().map(|d| diag_json(d, src, file)).collect();
            format!(
                "{{\"ok\":false,\"ticker\":null,\"hash\":null,\"code_hash\":null,\"text\":\"\",\"diags\":[{}]}}",
                diags.join(",")
            )
        }
    }
}

fn replay_error(error: &str, diags: &[String]) -> String {
    format!(
        "{{\"ok\":false,\"error\":{},\"diags\":[{}]}}",
        esc(error),
        diags.join(",")
    )
}

/// Export a Lean file and the readings for a daily CSV row-count rule. No code is executed by the exporter.
#[wasm_bindgen]
pub fn lean_replay(src: &str, csv: &str, since: &str, today: &str) -> String {
    if src.len() > 64 * 1024 {
        return replay_error("the rule exceeds 64 KiB", &[]);
    }
    if csv.len() > 1024 * 1024 {
        return replay_error("the CSV exceeds 1 MiB", &[]);
    }
    let rules = match tock::rule::from_source(src) {
        Ok(rules) if rules.len() == 1 => rules,
        Ok(_) => return replay_error("add exactly one counting rule", &[]),
        Err(diags) => {
            let rendered: Vec<String> = diags.iter().map(|d| diag_json(d, src, "rule.tock")).collect();
            return replay_error("the counting rule did not compile", &rendered);
        }
    };
    let rule = &rules[0];
    match tock::proof::daily_rows(rule, csv.as_bytes(), since, today) {
        Ok(replay) => {
            let readings: Vec<String> = replay
                .readings
                .iter()
                .map(|(period, value)| format!("{{\"period\":{},\"value\":\"{value}\"}}", esc(period)))
                .collect();
            format!(
                "{{\"ok\":true,\"ticker\":{},\"proof\":{},\"readings\":[{}],\"rule_hash\":{},\"code_hash\":{},\"source_hash\":{},\"diags\":[]}}",
                esc(&rule.ticker),
                esc(&replay.proof),
                readings.join(","),
                esc(&replay.rule_hash),
                esc(&replay.code_hash),
                esc(&replay.source_hash),
            )
        }
        Err(error) => replay_error(&error, &[]),
    }
}

/// A program from before December 2026 in today's words (`tock plain`):
/// `{ ok: true, plain, renamed: [[old, new]], left: [diags] }`, or `{ ok: false, error }`. `renamed`
/// is the accounts whose name changed, `left` what only a person can rewrite.
#[wasm_bindgen]
pub fn plain(src: &str) -> String {
    match tock::old::rewrite(src) {
        Ok(r) => {
            let renamed: Vec<String> = r
                .renamed
                .iter()
                .map(|(a, b)| format!("[{},{}]", esc(a), esc(b)))
                .collect();
            let left: Vec<String> = r.left.iter().map(|d| diag_json(d, src, "lib.tock")).collect();
            format!(
                "{{\"ok\":true,\"plain\":{},\"renamed\":[{}],\"left\":[{}]}}",
                esc(&r.source),
                renamed.join(","),
                left.join(",")
            )
        }
        Err(e) => table_error(&e),
    }
}

/// `[[name, message]]` for the six fixed error codes.
#[wasm_bindgen]
pub fn fixed_errors() -> String {
    let v: Vec<String> = tock::FIXED_ERRORS
        .iter()
        .map(|(a, b)| format!("[{},{}]", esc(a), esc(b)))
        .collect();
    format!("[{}]", v.join(","))
}
