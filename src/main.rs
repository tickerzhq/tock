//! `tock`: the CLI. Exit code 0 when it worked, 1 when it did not.

use std::env;
use std::fs;
use std::io::{BufRead, BufReader, IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::thread::{self, JoinHandle};
use std::time::{SystemTime, UNIX_EPOCH};

use tock::remap::{Generated, Remap};
use tock::rule::Vintage;

const OK: i32 = 0;
const FAILED: i32 = 1;

const HELP: &str = "\
tock: check, build and count the programs a person can read (.shi).

usage:
  tock demo             recount archived permit filings offline, then remove one row and count again
  tock demo --emit lean print the standalone Lean proof for the original sample
  tock new <name>       a new project: a program, a LiteSVM test, Anchor.toml
  tock build [dir]      turn every .shi into Anchor Rust, then `anchor build`
  tock test [dir]       build, then `cargo test`; prints the most compute a test used
  tock check [dir]      tock's own checks only. no anchor, no writes. fast, for CI
  tock expand <file>    print the Rust a .shi file turns into
  tock plain <path>     a program from before December 2026, in today's words (--write changes the files)
  tock explain [code]   what a check catches, the exploit behind it, the fix (e.g. SHI001)
  tock allowance <file> an agent's `allowance` as wallet policy JSON: Coinbase CDP, Turnkey, Privy
  tock rule <file>      a counting `rule` in plain English, with its hash (--emit for the rest)
  tock count <file> <data> count a CSV or JSON source file under a `rule`: one line per closed period
  tock prove <file> <data> --day <YYYY-MM-DD>  a Linux program for one day of the rule, its Lean theorem,
                           and the count it prints for the data (research demo, needs lean/proven built)
  tock intent <file>    prove a rule meets its stated intent (a .intent file) in Lean, and print its receipt
  tock evolve [dir]     run each language proposal through its proof, differential and benchmark gates
  tock verify <replay>  check a sealed Lean replay's sha256 and ML-DSA-65 signature

flags for any command that reads a .shi file:
  --old-words              read a file written before December 2026 as it was: `tock plain` in memory,
                           for a record that may not change

check flags:
  --json                   one JSON diagnostic per line on stdout, for editors and CI
  --locked                 also fail if a generated .rs is missing or stale

allowance flags:
  --to <cdp|turnkey|privy> just that wallet's policy, ready to send to its API

rule flags:
  --emit <text|json|hash|bindings|code-hash|ts|anchor|manifest>  one target: the words, the canonical
                           JSON, its sha256, the column bindings and their hash, the TypeScript
                           counter, the Anchor settlement program, its Cargo.toml

count flags:
                           a rule with a `vintage` counts a folder of dated copies: `tock count r.shi copies/`
  --since <YYYY-MM-DD>     periods from this day
  --today <YYYY-MM-DD>     count as if on this day: later periods are not closed yet (default: today, UTC)
  --json                   one JSON object per period
  --emit lean              a sealed Lean replay of the readings (check with `lean Replay.lean`): daily row
                           counts, sums over members, BLS monthly series. Signed ML-DSA-65 when
                           TICKERZ_MLDSA_SEED is set

prove flags:
  --day <YYYY-MM-DD>       the day to count
  --today <YYYY-MM-DD>     as for count: a day that is not over yet is refused (default: today, UTC)
  --at-least <N>           ask whether the count reaches N: the program prints 1 or 0
  --out <dir>              where the program and its certificate go (default: proven-<day>)

intent and evolve flags:
  --write                  write the Lean file and receipt (intent) or the ledger (evolve) instead of printing
  --locked                 fail if the committed receipt or ledger differs from this run

verify flags:
  --key <sha256>           the public key a signature must be by (default: the Tickerz company key)

build flags:
  --emit-only              write the .rs files and stop
  --no-log-ix-name         build with Anchor's `no-log-ix-name` (fewer CU)
  --fastest                --no-log-ix-name, every log left out, opt-level 3, fat LTO, 1 codegen unit
  --pretty                 colored output with headings
  --arch <v>               SBPF version for cargo build-sbf (the example's LiteSVM test wants v1)

exit codes: 0 when it worked, 1 when it did not.
Made by Tickerz, tickerz.com.
";

struct Flags {
    emit_only: bool,
    no_ix_name: bool,
    fastest: bool,
    pretty: bool,
    old_words: bool,
    arch: Option<String>,
    json: bool,
    locked: bool,
    write: bool,
    to: Option<String>,
    emit: Option<String>,
    since: Option<String>,
    today: Option<String>,
    key: Option<String>,
    day: Option<String>,
    at_least: Option<u32>,
    out: Option<PathBuf>,
}

struct Out {
    color: bool,
    pretty: bool,
}

impl Out {
    fn paint(&self, code: &str, s: &str) -> String {
        if self.color {
            format!("\x1b[{code}m{s}\x1b[0m")
        } else {
            s.to_string()
        }
    }
    fn say(&self, s: &str) {
        if self.pretty {
            println!("{} {}", self.paint("1;35", "\u{2503}"), self.paint("1;36", s));
        } else {
            println!("{s}");
        }
    }
    fn header(&self, s: &str) {
        if self.pretty {
            let bar = "\u{2501}".repeat(s.chars().count() + 4);
            println!("{}", self.paint("1;35", &format!("\u{250f}{bar}\u{2513}")));
            println!("{}", self.paint("1;35", &format!("\u{2503}  {s}  \u{2503}")));
            println!("{}", self.paint("1;35", &format!("\u{2517}{bar}\u{251b}")));
        }
    }
    fn verdict(&self, ok: bool) -> i32 {
        if ok {
            println!("{}", self.paint("1;32", "ok"));
            OK
        } else {
            println!("{}", self.paint("1;31", "failed"));
            FAILED
        }
    }
}

fn main() {
    std::process::exit(run());
}

fn run() -> i32 {
    let mut flags = Flags {
        emit_only: false,
        no_ix_name: false,
        fastest: false,
        pretty: false,
        old_words: false,
        arch: None,
        json: false,
        locked: false,
        write: false,
        to: None,
        emit: None,
        since: None,
        today: None,
        key: None,
        day: None,
        at_least: None,
        out: None,
    };
    let mut pos: Vec<String> = vec![];
    let mut args = env::args().skip(1).peekable();
    // The self-contained demo has a fixed input and date window. Never silently
    // accept unrelated build or count flags, especially when piping a proof.
    if args.next_if(|arg| arg == "demo").is_some() {
        return match cmd_demo(&args.collect::<Vec<_>>()) {
            Ok(()) => OK,
            Err(error) => {
                eprintln!("error: {error}");
                FAILED
            }
        };
    }
    while let Some(a) = args.next() {
        match a.as_str() {
            "--emit-only" => flags.emit_only = true,
            "--no-log-ix-name" => flags.no_ix_name = true,
            "--fastest" => {
                flags.fastest = true;
                flags.no_ix_name = true;
            }
            "--pretty" => flags.pretty = true,
            "--arch" => match args.next() {
                Some(a) => flags.arch = Some(a),
                None => {
                    eprintln!("error: --arch takes an SBPF version like v1");
                    return FAILED;
                }
            },
            "--old-words" => flags.old_words = true,
            "--json" => flags.json = true,
            "--to" => match args.next() {
                Some(t) if matches!(t.as_str(), "cdp" | "turnkey" | "privy") => flags.to = Some(t),
                _ => {
                    eprintln!("error: --to takes cdp, turnkey or privy");
                    return FAILED;
                }
            },
            "--locked" => flags.locked = true,
            "--write" => flags.write = true,
            "--key" => match args.next() {
                Some(k) if k.len() == 64 && k.bytes().all(|b| b.is_ascii_hexdigit()) => flags.key = Some(k),
                _ => {
                    eprintln!("error: --key takes the sha256 of a public key, 64 hex digits");
                    return FAILED;
                }
            },
            "--emit" => match args.next() {
                Some(t)
                    if matches!(
                        t.as_str(),
                        "text"
                            | "json"
                            | "hash"
                            | "bindings"
                            | "code-hash"
                            | "ts"
                            | "blood"
                            | "blood-package"
                            | "anchor"
                            | "manifest"
                            | "lean"
                    ) =>
                {
                    flags.emit = Some(t)
                }
                _ => {
                    eprintln!(
                        "error: --emit takes text, json, hash, bindings, code-hash, ts, blood, blood-package, anchor, manifest or lean"
                    );
                    return FAILED;
                }
            },
            "--at-least" => match args.next().and_then(|n| n.parse().ok()) {
                Some(n) => flags.at_least = Some(n),
                None => {
                    eprintln!("error: --at-least takes a whole number");
                    return FAILED;
                }
            },
            "--out" => match args.next() {
                Some(dir) => flags.out = Some(PathBuf::from(dir)),
                None => {
                    eprintln!("error: --out takes a folder");
                    return FAILED;
                }
            },
            "--day" => match args.next() {
                Some(d) if tock::rule::days_from_civil(&d).is_some() => flags.day = Some(d),
                _ => {
                    eprintln!("error: --day takes a date like 2026-12-07");
                    return FAILED;
                }
            },
            "--since" | "--today" => match args.next() {
                Some(d) if tock::rule::days_from_civil(&d).is_some() => {
                    if a == "--since" {
                        flags.since = Some(d)
                    } else {
                        flags.today = Some(d)
                    }
                }
                _ => {
                    eprintln!("error: {a} takes a date like 2026-12-07");
                    return FAILED;
                }
            },
            "-h" | "--help" | "help" if pos.is_empty() => {
                print!("{HELP}");
                return OK;
            }
            "-V" | "--version" => {
                println!("tock {}", env!("CARGO_PKG_VERSION"));
                return OK;
            }
            s if s.starts_with("--") => {
                match renamed(s) {
                    Some(now) => eprintln!("error: `{s}` is an old name: {now}"),
                    None => eprintln!("error: unknown flag `{s}`. `tock --help` lists them"),
                }
                return FAILED;
            }
            _ => pos.push(a),
        }
    }
    let tty = std::io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none();
    let out = Out {
        color: flags.pretty || tty,
        pretty: flags.pretty,
    };
    let cmd = pos.first().map(|s| s.as_str()).unwrap_or("help");
    if flags.emit.as_deref() == Some("lean") && (cmd != "count" || flags.json) {
        eprintln!("error: use `tock count ... --emit lean` or `tock demo --emit lean` without --json");
        return FAILED;
    }
    let dir = PathBuf::from(pos.get(1).map(|s| s.as_str()).unwrap_or("."));
    match cmd {
        "build" => {
            out.header("tock build");
            let (ok, _) = build(&out, &dir, &flags);
            out.verdict(ok)
        }
        "test" => cmd_test(&out, &dir, &flags),
        "check" => cmd_check(&out, &dir, &flags),
        "new" => match pos.get(1) {
            Some(name) => cmd_new(&out, name),
            None => {
                eprintln!("error: `new` needs a name: `tock new counter`");
                FAILED
            }
        },
        "expand" => match pos.get(1) {
            Some(f) => cmd_expand(&out, Path::new(f), &flags),
            None => {
                eprintln!("error: `expand` needs a file: `tock expand lib.shi`");
                FAILED
            }
        },
        "plain" => match pos.get(1) {
            Some(path) => cmd_plain(&out, Path::new(path), &flags),
            None => {
                eprintln!("error: `plain` needs a file: `tock plain lib.shi`");
                FAILED
            }
        },
        "explain" => cmd_explain(pos.get(1).map(|s| s.as_str())),
        "allowance" => match pos.get(1) {
            Some(f) => cmd_allowance(Path::new(f), &flags),
            None => {
                eprintln!("error: `allowance` needs a file: `tock allowance agent.shi --to turnkey`");
                FAILED
            }
        },
        "rule" => match pos.get(1) {
            Some(f) => cmd_rule(Path::new(f), &flags),
            None => {
                eprintln!("error: `rule` needs a file: `tock rule rules/layoffs.shi`");
                FAILED
            }
        },
        "count" => match (pos.get(1), pos.get(2)) {
            (Some(f), Some(data)) => cmd_count(Path::new(f), Path::new(data), &flags),
            _ => {
                eprintln!("error: `count` needs a rule and its data: `tock count rules/layoffs.shi ar539.csv`");
                FAILED
            }
        },
        "prove" => match (pos.get(1), pos.get(2), flags.day.as_deref()) {
            (Some(f), Some(data), Some(day)) => match cmd_prove(Path::new(f), Path::new(data), day, &flags) {
                Ok(()) => OK,
                Err(error) => {
                    eprintln!("error: {error}");
                    FAILED
                }
            },
            _ => {
                eprintln!("error: `prove` needs a rule, its data and a day: `tock prove rules/perm.shi perm.csv --day 2026-12-07`");
                FAILED
            }
        },
        "intent" => match pos.get(1) {
            Some(f) => cmd_intent(f, &flags),
            None => {
                eprintln!("error: `intent` needs a file: `tock intent rules/hours70.intent`");
                FAILED
            }
        },
        "evolve" => cmd_evolve(pos.get(1).map(String::as_str).unwrap_or("proposals"), &flags),
        "verify" => match pos.get(1) {
            Some(f) => cmd_verify(Path::new(f), &flags),
            None => {
                eprintln!("error: `verify` needs a file: `tock verify replays/jobs.lean`");
                FAILED
            }
        },
        "help" => {
            print!("{HELP}");
            OK
        }
        _ => {
            match renamed(cmd) {
                Some(now) => eprintln!("error: `{cmd}` is an old name: {now}"),
                None => {
                    print!("{HELP}");
                    eprintln!("error: no command `{cmd}`");
                }
            }
            FAILED
        }
    }
}

fn now() -> (u64, u64) {
    let d = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    (d.as_secs(), d.as_nanos() as u64)
}

/// What an old flag or command is called now.
fn renamed(old: &str) -> Option<&'static str> {
    tock::old::COMMANDS.iter().find(|(w, _)| *w == old).map(|(_, now)| *now)
}

/// A program's text. With `--old-words`, a file from before December 2026 is read in today's words.
fn read_program(file: &Path, flags: &Flags) -> Result<String, String> {
    let src = fs::read_to_string(file).map_err(|e| format!("can't read {}: {e}", file.display()))?;
    if !flags.old_words {
        return Ok(src);
    }
    tock::old::rewrite(&src)
        .map(|r| r.source)
        .map_err(|e| format!("{}: {e}", file.display()))
}

// ---------------------------------------------------------------------------
// build

fn find_shi(dir: &Path, found: &mut Vec<PathBuf>) {
    if dir.is_file() {
        if dir.extension().map(|x| x == "shi").unwrap_or(false) {
            found.push(dir.to_path_buf());
        }
        return;
    }
    let rd = match fs::read_dir(dir) {
        Ok(r) => r,
        Err(_) => return,
    };
    let mut entries: Vec<_> = rd.flatten().collect();
    entries.sort_by_key(|e| e.path());
    for e in entries {
        let p = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        if p.is_dir() {
            if matches!(name.as_str(), "target" | "node_modules" | ".git" | ".anchor") {
                continue;
            }
            find_shi(&p, found);
        } else if p.extension().map(|x| x == "shi").unwrap_or(false) {
            found.push(p);
        }
    }
}

/// A file's path relative to the project; a file checked on its own shows as typed.
fn shown_path(f: &Path, dir: &Path) -> String {
    match f.strip_prefix(dir) {
        Ok(p) if !p.as_os_str().is_empty() => p.display().to_string(),
        _ => f.display().to_string(),
    }
}

fn has_rust_tests(dir: &Path) -> bool {
    let rd = match fs::read_dir(dir) {
        Ok(r) => r,
        Err(_) => return false,
    };
    for e in rd.flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        if p.is_dir() {
            if matches!(name.as_str(), "target" | "node_modules" | ".git" | ".anchor") {
                continue;
            }
            if has_rust_tests(&p) {
                return true;
            }
        } else if p.extension().map(|x| x == "rs").unwrap_or(false) {
            if let Ok(s) = fs::read_to_string(&p) {
                if s.contains("#[test]") && !s.contains("@generated by tock") {
                    return true;
                }
            }
        }
    }
    false
}

fn on_path(bin: &str) -> bool {
    env::var_os("PATH")
        .map(|paths| env::split_paths(&paths).any(|p| p.join(bin).is_file()))
        .unwrap_or(false)
}

struct Transpiled {
    ok: bool,
    programs: Vec<String>,
    tests: bool,
    generated: Vec<Generated>,
}

/// Transpile every .shi under `dir` and write the .rs next to each.
fn transpile_all(out: &Out, dir: &Path, flags: &Flags) -> Transpiled {
    let mut files = vec![];
    find_shi(dir, &mut files);
    let mut t = Transpiled {
        ok: true,
        programs: vec![],
        tests: false,
        generated: vec![],
    };
    if files.is_empty() {
        eprintln!("error: no .shi files under {}", dir.display());
        t.ok = false;
        return t;
    }
    let color = stderr_color(out);
    for f in files {
        let src = match read_program(&f, flags) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("error: {e}");
                t.ok = false;
                continue;
            }
        };
        let name = f
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let opts = tock::Options {
            strip_logs: flags.fastest,
            source_name: name,
        };
        let shown = shown_path(&f, dir);
        match tock::transpile(&src, &opts) {
            Ok(o) => {
                for d in &o.diags {
                    eprint!("{}", d.render(&shown, &src, color));
                }
                t.tests |= o.has_tests;
                t.programs.extend(o.program.clone());
                let target = f.with_extension("rs");
                let unchanged = fs::read_to_string(&target).map(|s| s == o.rust).unwrap_or(false);
                if !unchanged {
                    if let Err(e) = fs::write(&target, &o.rust) {
                        eprintln!("error: can't write {}: {e}", target.display());
                        t.ok = false;
                        continue;
                    }
                }
                out.say(&format!(
                    "wrote {shown} -> {}",
                    target.strip_prefix(dir).unwrap_or(&target).display()
                ));
                t.generated.push(Generated {
                    rs: target,
                    shi: shown,
                    src,
                    map: o.map,
                });
            }
            Err(diags) => {
                t.ok = false;
                for d in &diags {
                    eprint!("{}", d.render(&shown, &src, color));
                }
            }
        }
    }
    t
}

/// Build, and hand back the generated files so test failures can be mapped too.
fn build(out: &Out, dir: &Path, flags: &Flags) -> (bool, Vec<Generated>) {
    let t = transpile_all(out, dir, flags);
    if !t.tests && dir.is_dir() && !has_rust_tests(dir) {
        let w = tock::Diag::warning("no tests found.", 0, 0, 1, "");
        eprint!("{}", w.render("", "", out.color));
    }
    if !t.ok {
        return (false, t.generated);
    }
    if flags.emit_only {
        return (true, t.generated);
    }
    if dir.is_file() {
        out.say("one file, so the Rust is written next to it. build the project folder to compile it.");
        return (true, t.generated);
    }
    let mut cmd = if dir.join("Anchor.toml").is_file() && on_path("anchor") {
        let mut c = Command::new("anchor");
        c.arg("build");
        if let Some(a) = &flags.arch {
            c.args(["--arch", a]);
        }
        if flags.no_ix_name {
            c.args(["--", "--features", "no-log-ix-name"]);
        }
        c
    } else if dir.join("Cargo.toml").is_file() {
        if on_path("cargo-build-sbf") {
            let mut c = Command::new("cargo");
            c.arg("build-sbf");
            if let Some(a) = &flags.arch {
                c.args(["--arch", a]);
            }
            if flags.no_ix_name {
                c.args(["--features", "no-log-ix-name"]);
            }
            c
        } else {
            let mut c = Command::new("cargo");
            c.arg("check");
            c
        }
    } else {
        out.say("no Anchor.toml or Cargo.toml here. transpiled only.");
        return (true, t.generated);
    };
    if flags.fastest {
        cmd.env("CARGO_PROFILE_RELEASE_OPT_LEVEL", "3")
            .env("CARGO_PROFILE_RELEASE_LTO", "fat")
            .env("CARGO_PROFILE_RELEASE_CODEGEN_UNITS", "1")
            // overflow checks stay on: a wrapped balance is a bug.
            .env("CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS", "true");
    }
    cmd.current_dir(dir);
    let ok = match run_mapped(cmd, out, dir, &t.generated) {
        Ok(s) => s.success(),
        Err(e) => {
            eprintln!("error: couldn't run the build: {e}");
            false
        }
    };
    (ok, t.generated)
}

fn stderr_color(out: &Out) -> bool {
    out.color && std::io::stderr().is_terminal() || out.pretty
}

/// Run a compiler with its stderr passed through [`Remap`], so errors in generated
/// .rs files also point at the .shi they came from.
fn run_mapped(mut cmd: Command, out: &Out, dir: &Path, generated: &[Generated]) -> std::io::Result<ExitStatus> {
    let color = stderr_color(out);
    if color {
        cmd.env("CARGO_TERM_COLOR", "always");
    }
    cmd.stderr(Stdio::piped());
    let mut child = cmd.spawn()?;
    let pump = pump_stderr(child.stderr.take(), Remap::new(dir, generated.to_vec(), color));
    let status = child.wait();
    let _ = pump.join();
    status
}

fn pump_stderr<R: Read + Send + 'static>(stream: Option<R>, mut remap: Remap) -> JoinHandle<()> {
    thread::spawn(move || {
        let Some(stream) = stream else { return };
        let mut reader = BufReader::new(stream);
        let mut buf = vec![];
        let err = std::io::stderr();
        loop {
            buf.clear();
            match reader.read_until(b'\n', &mut buf) {
                Ok(0) | Err(_) => break,
                Ok(_) => {}
            }
            let line = String::from_utf8_lossy(&buf);
            let mut lock = err.lock();
            for l in remap.line(line.trim_end_matches(['\n', '\r'])) {
                let _ = writeln!(lock, "{l}");
            }
        }
        let mut lock = err.lock();
        for l in remap.finish() {
            let _ = writeln!(lock, "{l}");
        }
    })
}

// ---------------------------------------------------------------------------
// test

fn cmd_test(out: &Out, dir: &Path, flags: &Flags) -> i32 {
    out.header("tock test");
    let (built, generated) = build(out, dir, flags);
    if !built {
        return out.verdict(false);
    }
    let color = stderr_color(out);
    let mut cmd = Command::new("cargo");
    cmd.args(["test", "--", "--nocapture"])
        .current_dir(dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if color {
        cmd.env("CARGO_TERM_COLOR", "always");
    }
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: couldn't run cargo test: {e}");
            return FAILED;
        }
    };
    let pump = pump_stderr(child.stderr.take(), Remap::new(dir, generated, color));
    let (mut passed, mut failed) = (0u64, 0u64);
    let mut cu: Option<u64> = None;
    if let Some(so) = child.stdout.take() {
        let stdout = std::io::stdout();
        for line in BufReader::new(so).lines().map_while(Result::ok) {
            {
                let mut lock = stdout.lock();
                let _ = writeln!(lock, "{line}");
            }
            if let Some(rest) = line.strip_prefix("test result: ") {
                for part in rest.split(';') {
                    let p = part
                        .trim()
                        .trim_start_matches("ok.")
                        .trim_start_matches("FAILED.")
                        .trim();
                    if let Some(n) = p.strip_suffix(" passed").and_then(|n| n.trim().parse::<u64>().ok()) {
                        passed += n;
                    }
                    if let Some(n) = p.strip_suffix(" failed").and_then(|n| n.trim().parse::<u64>().ok()) {
                        failed += n;
                    }
                }
            }
            if let Some(n) = parse_cu(&line) {
                cu = Some(cu.map_or(n, |c: u64| c.max(n)));
            }
        }
    }
    let status = child.wait().map(|s| s.success()).unwrap_or(false);
    let _ = pump.join();
    if let Some(c) = cu {
        out.say(&format!("compute: {} CU at most", group_digits(c)));
    }
    let ok = status && failed == 0;
    if passed + failed == 0 && status {
        let w = tock::Diag::warning("no tests found.", 0, 0, 1, "");
        eprint!("{}", w.render("", "", out.color));
    } else if !status && failed == 0 {
        out.say("the tests did not compile.");
    } else {
        out.say(&format!("{passed} passed, {failed} failed"));
    }
    out.verdict(ok)
}

fn group_digits(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// What a test printed as "compute: 4,210 CU", or Solana's "consumed 4210 of 200000 compute units".
fn parse_cu(line: &str) -> Option<u64> {
    let digits = |s: &str| -> Option<u64> {
        let d: String = s
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == ',')
            .filter(|c| *c != ',')
            .collect();
        d.parse().ok()
    };
    // projects made before December 2026 print the old word
    for said in ["compute: ", tock::old::COMPUTE] {
        if let Some(i) = line.find(said) {
            return digits(&line[i + said.len()..]);
        }
    }
    if let Some(i) = line.find(" consumed ") {
        if line.contains("compute units") {
            return digits(&line[i + " consumed ".len()..]);
        }
    }
    None
}

// ---------------------------------------------------------------------------
// check, new

fn cmd_check(out: &Out, dir: &Path, flags: &Flags) -> i32 {
    let color = stderr_color(out);
    let (mut errors, mut warnings) = (0usize, 0usize);
    let mut codes: Vec<&'static str> = vec![];
    let mut report = |file: &str, src: &str, d: &tock::Diag| {
        if d.is_error() {
            errors += 1;
        } else {
            warnings += 1;
        }
        if let Some(c) = d.code {
            if !codes.contains(&c) {
                codes.push(c);
            }
        }
        if flags.json {
            println!("{}", d.to_json(file));
        } else {
            eprint!("{}", d.render(file, src, color));
        }
    };
    let mut files = vec![];
    find_shi(dir, &mut files);
    if files.is_empty() {
        let msg = format!("no .shi files under {}.", dir.display());
        report("", "", &tock::Diag::error(msg, 0, 0, 1, ""));
    }
    let mut tests = false;
    for f in &files {
        let shown = shown_path(f, dir);
        let src = match read_program(f, flags) {
            Ok(s) => s,
            Err(e) => {
                report(&shown, "", &tock::Diag::error(e, 0, 0, 1, ""));
                continue;
            }
        };
        let opts = tock::Options {
            strip_logs: flags.fastest,
            source_name: f
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
        };
        match tock::transpile(&src, &opts) {
            Ok(o) => {
                tests |= o.has_tests;
                for d in &o.diags {
                    report(&shown, &src, d);
                }
                if flags.locked {
                    let target = f.with_extension("rs");
                    let rs = target.strip_prefix(dir).unwrap_or(&target).display().to_string();
                    let stale = match fs::read_to_string(&target) {
                        Ok(s) if s == o.rust => None,
                        Ok(_) => Some(tock::Diag::error(
                            format!("`{rs}` is stale. run `tock build --emit-only` and commit it."),
                            0,
                            0,
                            1,
                            "it does not match its .shi",
                        )),
                        Err(_) => Some(tock::Diag::error(
                            format!("`{rs}` is missing. run `tock build --emit-only` and commit it."),
                            0,
                            0,
                            1,
                            "--locked wants the generated Rust checked in",
                        )),
                    };
                    if let Some(d) = stale {
                        report(&rs, "", &d);
                    }
                }
            }
            Err(diags) => {
                for d in &diags {
                    report(&shown, &src, d);
                }
            }
        }
    }
    if !files.is_empty() && !tests && dir.is_dir() && !has_rust_tests(dir) {
        report("", "", &tock::Diag::warning("no tests found.", 0, 0, 1, ""));
    }
    if flags.json {
        return if errors == 0 { OK } else { FAILED };
    }
    let n = |k: usize, what: &str| {
        if k == 1 {
            format!("1 {what}")
        } else {
            format!("{k} {what}s")
        }
    };
    out.say(&format!(
        "checked {}. {}, {}.",
        n(files.len(), "file"),
        n(errors, "error"),
        n(warnings, "warning")
    ));
    if !codes.is_empty() {
        let list: Vec<String> = codes.iter().map(|c| format!("`tock explain {c}`")).collect();
        eprintln!("what each check catches and why: {}", list.join(", "));
    }
    out.verdict(errors == 0)
}

/// `tock explain SHI001`: the check's page, as text. With no code, every check.
fn cmd_explain(code: Option<&str>) -> i32 {
    match code {
        None => {
            println!("the checks. `tock explain <code>` for one.\n");
            for c in tock::guard::CHECKS {
                println!("  {}  {}", c.code, c.title);
            }
            OK
        }
        Some(code) => match tock::guard::explain(code) {
            Some(c) => {
                print!("{}", c.doc);
                OK
            }
            None => {
                eprintln!("error: no check `{code}`. `tock explain` lists them.");
                FAILED
            }
        },
    }
}

fn cmd_new(out: &Out, name: &str) -> i32 {
    use tock::scaffold;
    if let Some(why) = scaffold::check_name(name) {
        eprintln!("error: {why}");
        return FAILED;
    }
    let root = Path::new(name);
    let taken = root.exists() && fs::read_dir(root).map(|mut d| d.next().is_some()).unwrap_or(true);
    if taken {
        eprintln!("error: `{name}` already exists and isn't empty.");
        return FAILED;
    }
    let id = scaffold::new_program_id();
    for (rel, body) in scaffold::files(name, &id) {
        let p = root.join(&rel);
        let written = p
            .parent()
            .map(fs::create_dir_all)
            .unwrap_or(Ok(()))
            .and_then(|_| fs::write(&p, body));
        if let Err(e) = written {
            eprintln!("error: can't write {}: {e}", p.display());
            return FAILED;
        }
    }
    // write lib.rs now, so the Rust you're getting is right there to read
    let program = scaffold::program_name(name);
    let shi = root.join("programs").join(&program).join("src").join("lib.shi");
    let src = fs::read_to_string(&shi).unwrap_or_default();
    match tock::transpile(&src, &tock::Options::default()) {
        Ok(o) => {
            if let Err(e) = fs::write(shi.with_extension("rs"), o.rust) {
                eprintln!("error: can't write lib.rs: {e}");
                return FAILED;
            }
        }
        Err(diags) => {
            for d in &diags {
                eprint!("{}", d.render(&shi.display().to_string(), &src, stderr_color(out)));
            }
            eprintln!("error: the template does not compile. This is a bug in tock: please open an issue.");
            return FAILED;
        }
    }
    out.header("tock new");
    out.say(&format!("made {name}/"));
    let made = [
        (format!("programs/{program}/src/lib.shi"), "your program"),
        (
            format!("programs/{program}/src/lib.rs"),
            "the Rust it turns into. Do not edit it",
        ),
        (format!("programs/{program}/tests/{program}.rs"), "a LiteSVM test"),
    ];
    let w = made.iter().map(|(p, _)| p.len()).max().unwrap_or(0);
    for (p, what) in &made {
        out.say(&format!("  {p:<w$}  {what}"));
    }
    out.say("next:");
    out.say(&format!("  cd {name}"));
    out.say("  tock check            tock's checks. needs nothing else");
    out.say("  tock test --arch v1   build and test. needs the Solana CLI and Anchor 1.2");
    out.say(&format!(
        "program id {id} is fine for localnet. to deploy, put the address from `anchor keys list` in `declare_id!` and Anchor.toml."
    ));
    out.verdict(true)
}

// ---------------------------------------------------------------------------
// expand

fn cmd_expand(out: &Out, file: &Path, flags: &Flags) -> i32 {
    let src = match read_program(file, flags) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: {e}");
            return FAILED;
        }
    };
    let name = file
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let opts = tock::Options {
        strip_logs: flags.fastest,
        source_name: name,
    };
    let shown = file.display().to_string();
    let color = stderr_color(out);
    match tock::transpile(&src, &opts) {
        Ok(o) => {
            for d in &o.diags {
                eprint!("{}", d.render(&shown, &src, color));
            }
            print!("{}", o.rust);
            OK
        }
        Err(diags) => {
            for d in &diags {
                eprint!("{}", d.render(&shown, &src, color));
            }
            FAILED
        }
    }
}

/// The one rule in a file, or the diagnostics that refuse it.
fn load_rule(file: &Path, flags: &Flags) -> Result<tock::rule::Rule, i32> {
    let src = match read_program(file, flags) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: {e}");
            return Err(FAILED);
        }
    };
    let shown = file.display().to_string();
    let color = std::io::stderr().is_terminal() && env::var_os("NO_COLOR").is_none();
    match tock::rule::from_source(&src) {
        Ok(mut rules) if rules.len() == 1 => Ok(rules.remove(0)),
        Ok(_) => {
            eprintln!("error: one rule in a file: {shown} has more");
            Err(FAILED)
        }
        Err(diags) => {
            for d in &diags {
                eprint!("{}", d.render(&shown, &src, color));
            }
            Err(FAILED)
        }
    }
}

/// The path a generated file names as its source: relative, with forward slashes.
fn rule_path(file: &Path) -> String {
    file.to_string_lossy().replace('\\', "/")
}

fn cmd_rule(file: &Path, flags: &Flags) -> i32 {
    let r = match load_rule(file, flags) {
        Ok(r) => r,
        Err(c) => return c,
    };
    let from = rule_path(file);
    if tock::rule::vintage_unstated(&r) {
        let then = if tock::rule::settleable(&r) {
            "A new version of the rule must"
        } else {
            "No market may settle on it until it does"
        };
        eprintln!("note: {from} never says which version of a revised number counts. {then}: `tock explain SHI010`");
    }
    match flags.emit.as_deref().unwrap_or("text") {
        "json" => println!("{}", r.json()),
        "hash" => println!("{}", r.hash()),
        "bindings" => println!("{}", r.bindings_json()),
        "code-hash" => println!("{}", r.code_hash()),
        "ts" => print!("{}", tock::rule::typescript(&r, &from)),
        "blood" | "blood-package" => {
            if let Some(why) = tock::rule::blood::unsupported(&r) {
                eprintln!("error: {why} ({from})");
                return FAILED;
            }
            if flags.emit.as_deref() == Some("blood") {
                print!("{}", tock::rule::blood::counter(&r, &from));
            } else {
                print!("{}", tock::rule::blood::package(&r));
            }
        }
        "anchor" | "manifest" => {
            if !tock::rule::settleable(&r) {
                eprintln!("error: settlement requires `rights clean`, `grade reference` and a `vintage` that becomes final (`first_published` or `as_of`) in {from}");
                return FAILED;
            }
            let out = if flags.emit.as_deref() == Some("anchor") {
                tock::rule::anchor(&r, &from)
            } else {
                r.settle_on.as_ref().map(|_| tock::rule::anchor_manifest(&r))
            };
            match out {
                Some(s) => print!("{s}"),
                None => {
                    eprintln!(
                        "error: {from} doesn't say how a market settles: add `settle on solana \"...\" when final;`"
                    );
                    return FAILED;
                }
            }
        }
        _ => print!("{}", tock::rule::text(&r, &from)),
    }
    OK
}

/// Embed the same New Orleans sample as /play/lean so an installed binary works offline.
fn cmd_demo(args: &[String]) -> Result<(), String> {
    const USAGE: &str = "usage: tock demo [--emit lean]";
    const SRC: &str = include_str!("../site/fixtures/lean/perm.shi");
    const CSV: &str = include_str!("../site/fixtures/lean/perm.csv");
    let emit = match args {
        [] => false,
        [flag, value] if flag == "--emit" && value == "lean" => true,
        [flag] if flag == "-h" || flag == "--help" => {
            println!("{USAGE}");
            return Ok(());
        }
        _ => return Err(USAGE.into()),
    };

    let rules = tock::rule::from_source(SRC).map_err(|_| "the bundled permit rule failed to compile")?;
    let [rule] = rules.as_slice() else {
        return Err("expected one bundled permit rule".into());
    };
    let replay = |csv: &str| tock::proof::daily_rows(rule, csv.as_bytes(), "2026-12-05", "2026-12-08");
    let original = replay(CSV)?;
    if emit {
        let seed = env::var(tock::seal::SEED_ENV).ok();
        print!("{}", tock::seal::seal(&original.proof, seed.as_deref())?);
        return Ok(());
    }

    // Keep the header and remove the first filing from the in-memory copy.
    let mut lines = CSV.splitn(3, '\n');
    let (Some(header), Some(removed), Some(rest)) = (lines.next(), lines.next(), lines.next()) else {
        return Err("expected dated rows in the bundled CSV".into());
    };
    let changed = replay(&format!("{header}\n{rest}"))?;
    let date = removed.get(..10).ok_or("missing filing date")?;
    let before = original.readings.get(date).ok_or("missing daily count")?;
    let after = changed.readings.get(date).ok_or("missing revised count")?;

    println!("${} · New Orleans permit filings · archived sample", rule.ticker);
    println!("Count each row once on its filing date.\n");
    println!("  period day = {};", rule.period.name);
    println!("  count rows;\n");
    for (day, total) in &original.readings {
        println!("  {day}  {total:>3} filings");
    }
    println!("\nRemove one row in memory and run the same rule again.");
    println!("  {date}   {before} -> {after} filings\n");
    println!("Rule hash (SHA-256)\n{}\n", original.rule_hash);
    println!("Check the original counts with Lean 4.36.0");
    println!("  tock demo --emit lean > Replay.lean");
    println!("  lean Replay.lean\n");
    println!("Lean checks the totals over the supplied dates.");
    println!("CSV parsing and source authenticity are outside the proof.\n");
    println!("Try your own CSV at https://tock.tickerz.com/play/lean");
    Ok(())
}

/// The day it is now, in UTC.
fn today() -> String {
    tock::rule::civil_from_days((now().0 / 86_400) as i64)
}

/// A Lean replay, sealed with its sha256 always, and signed when the seed is in this environment.
fn print_sealed(proof: Result<String, String>) -> i32 {
    let seed = env::var(tock::seal::SEED_ENV).ok();
    match proof.and_then(|proof| tock::seal::seal(&proof, seed.as_deref())) {
        Ok(sealed) => {
            print!("{sealed}");
            OK
        }
        Err(error) => {
            eprintln!("error: {error}");
            FAILED
        }
    }
}

/// The files the rule reads in a folder of dated copies: a name starts with the UTC day the copy was recorded,
/// `2026-12-13.json`. A file the vintage does not read is never opened, so nothing in it can stop the count.
/// `latest` counts one copy, so an older one is listed with no text, for its day alone, unless `every` asks for
/// them all, as a proof does.
fn dated_copies(v: &Vintage, dir: &Path, today: &str, every: bool) -> Result<Vec<tock::rule::Copy>, String> {
    if !dir.is_dir() {
        return Err(format!(
            "this rule names a vintage, so it needs to know when each copy of the source was recorded. Pass a folder of copies named by the day, like 2026-12-13.json, not {}",
            dir.display()
        ));
    }
    let mut files = vec![];
    for entry in fs::read_dir(dir).map_err(|e| format!("can't read {}: {e}", dir.display()))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let day = name.get(..10).filter(|d| tock::rule::days_from_civil(d).is_some());
        let day = match (day, v) {
            (Some(day), _) => day,
            (None, Vintage::AsOf(_)) => continue,
            (None, _) => {
                return Err(format!(
                    "{} doesn't start with the day it was recorded, like 2026-12-13.json",
                    path.display()
                ))
            }
        };
        if !v.reads(day, today) {
            continue;
        }
        files.push((day.to_string(), path));
    }
    let newest = files.iter().map(|(day, _)| day.clone()).max();
    let one = !every && matches!(v, Vintage::Latest);
    files
        .into_iter()
        .map(|(recorded, path)| {
            if one && Some(&recorded) != newest.as_ref() {
                let text = String::new();
                return Ok(tock::rule::Copy { recorded, text });
            }
            let bytes = fs::read(&path).map_err(|e| format!("can't read {}: {e}", path.display()))?;
            let text = String::from_utf8_lossy(&bytes).into_owned();
            Ok(tock::rule::Copy { recorded, text })
        })
        .collect()
}

/// `tock count` for a rule with a vintage: every line names the day of the copy it was read from.
fn count_dated(r: &tock::rule::Rule, v: &Vintage, dir: &Path, since: &str, today: &str, flags: &Flags) -> i32 {
    let lean = flags.emit.as_deref() == Some("lean");
    let copies = match dated_copies(v, dir, today, lean) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: {e}");
            return FAILED;
        }
    };
    if lean {
        return print_sealed(tock::proof::vintage(r, &copies, since, today));
    }
    match tock::rule::count_copies(r, &copies, since, today) {
        Ok(periods) => {
            for (p, x) in &periods {
                if flags.json {
                    println!(
                        "{{\"ticker\":\"{}\",\"period\":\"{p}\",\"value\":\"{}\",\"recorded\":\"{}\",\"rule_hash\":\"{}\"}}",
                        r.ticker,
                        x.value,
                        x.recorded,
                        r.hash()
                    );
                } else {
                    println!("{p} {} recorded {}", x.value, x.recorded);
                }
            }
            OK
        }
        Err(e) if e == "no_copy_on_as_of_day" => {
            eprintln!(
                "error: {e}: the rule counts the copy of the source recorded on its `as_of` day, and {} has none. An older copy can't show what the source said that day",
                dir.display()
            );
            FAILED
        }
        Err(e) => {
            eprintln!("error: {e}");
            FAILED
        }
    }
}

fn cmd_count(file: &Path, data: &Path, flags: &Flags) -> i32 {
    let r = match load_rule(file, flags) {
        Ok(r) => r,
        Err(c) => return c,
    };
    let today = flags.today.clone().unwrap_or_else(today);
    let since = flags.since.as_deref().unwrap_or("0000-01-01");
    if let Some(v) = &r.vintage {
        return count_dated(&r, v, data, since, &today, flags);
    }
    let bytes = match fs::read(data) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("error: can't read {}: {e}", data.display());
            return FAILED;
        }
    };
    if flags.emit.as_deref() == Some("lean") {
        return print_sealed(tock::proof::replay(&r, &bytes, since, &today).map(|replay| replay.proof));
    }
    let text = String::from_utf8_lossy(&bytes);
    match tock::rule::count(&r, &text, since, &today) {
        Ok(periods) => {
            for (p, v) in &periods {
                if flags.json {
                    println!(
                        "{{\"ticker\":\"{}\",\"period\":\"{p}\",\"value\":\"{v}\",\"rule_hash\":\"{}\"}}",
                        r.ticker,
                        r.hash()
                    );
                } else {
                    println!("{p} {v}");
                }
            }
            OK
        }
        Err(e) => {
            eprintln!("error: {e}");
            FAILED
        }
    }
}

/// One day of a rule as a Linux program. The compiler in `lean/proven` writes the program and its
/// certificate, Lean's kernel checks the certificate, and only then the program runs on the data.
fn cmd_prove(file: &Path, data: &Path, day: &str, flags: &Flags) -> Result<(), String> {
    let r = load_rule(file, flags).map_err(|_| "the rule does not compile".to_string())?;
    let sentence = tock::prove::sentence(&r, day, flags.at_least)?;
    let rows = fs::read(data).map_err(|e| format!("can't read {}: {e}", data.display()))?;
    let today = flags.today.clone().unwrap_or_else(today);
    tock::prove::reported(&r, day, &String::from_utf8_lossy(&rows), &today)?;
    let home = env::var_os("TOCK_PROVEN")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("lean/proven"));
    let tool = home.join(".lake/build/bin/proven");
    if !tool.is_file() {
        return Err(format!(
            "no proven compiler at {}. Build it with `sh lean/proven/build.sh`, or set TOCK_PROVEN to its folder",
            tool.display()
        ));
    }
    let bytes = fs::File::open(data).map_err(|e| format!("can't read {}: {e}", data.display()))?;
    let out = flags
        .out
        .clone()
        .unwrap_or_else(|| PathBuf::from(format!("proven-{day}")));
    fs::create_dir_all(&out).map_err(|e| format!("can't make {}: {e}", out.display()))?;
    let out = fs::canonicalize(&out).map_err(|e| e.to_string())?;
    let (program, certificate) = (out.join("count"), out.join("Certificate.lean"));
    let run = |what: &str, command: &mut Command| -> Result<String, String> {
        let done = command.output().map_err(|e| format!("can't start {what}: {e}"))?;
        if !done.status.success() {
            return Err(format!(
                "{what} failed\n{}{}",
                String::from_utf8_lossy(&done.stdout),
                String::from_utf8_lossy(&done.stderr)
            ));
        }
        Ok(String::from_utf8_lossy(&done.stdout).into_owned())
    };
    run(
        "the compiler",
        Command::new(&tool)
            .arg("build")
            .arg(&sentence)
            .arg(&program)
            .arg(&certificate),
    )?;
    let about = fs::read_to_string(&certificate).map_err(|e| e.to_string())?;
    if tock::prove::certified(&about) != fs::read(&program).ok() {
        return Err("the certificate is about another program".into());
    }
    println!("rule        {sentence}");
    println!(
        "program     {} ({} bytes)",
        program.display(),
        fs::metadata(&program).map_err(|e| e.to_string())?.len()
    );
    println!("certificate {}", certificate.display());
    let said = run(
        "Lean",
        Command::new("lake")
            .args(["env", "lean"])
            .arg(&certificate)
            .current_dir(&home),
    )?;
    if said.trim() != tock::prove::ACCEPTED {
        return Err(format!("Lean did not accept the certificate as expected:\n{said}"));
    }
    println!("checked     by Lean's kernel, for every file under 2^61 bytes: this count, or none if a read fails");
    let printed = run("the program", Command::new(&program).stdin(bytes))
        .map_err(|e| format!("{e}It gives no count when the file can't be read to its end."))?;
    println!("printed     {}", tock::prove::meaning(&printed)?);
    Ok(())
}

/// Check a sealed Lean replay: its sha256, and its ML-DSA-65 signature by the Tickerz key (or `--key`).
fn cmd_verify(file: &Path, flags: &Flags) -> i32 {
    let text = match fs::read_to_string(file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: can't read {}: {e}", file.display());
            return FAILED;
        }
    };
    let pin = flags.key.as_deref().unwrap_or(tock::seal::COMPANY_KEY_SHA256);
    match tock::seal::check(&text, Some(pin)) {
        Ok(tock::seal::Checked {
            sha256,
            signer: Some(key),
        }) => {
            println!("sha256 {sha256}");
            println!("ML-DSA-65 signature holds, key {key}");
            println!("now check the replay itself: lean {}", file.display());
            OK
        }
        Ok(tock::seal::Checked { sha256, signer: None }) => {
            println!("sha256 {sha256}");
            eprintln!("unsigned: the hash holds, but no key signed this replay");
            FAILED
        }
        Err(error) => {
            eprintln!("error: {error}");
            FAILED
        }
    }
}

/// `tock allowance <file>`: every `allowance` in a file, as the policy JSON each wallet takes.
/// JSON goes to stdout, so it can be piped into a wallet's API; notes and errors go to stderr.
fn cmd_allowance(file: &Path, flags: &Flags) -> i32 {
    let src = match read_program(file, flags) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: {e}");
            return FAILED;
        }
    };
    let shown = file.display().to_string();
    let color = std::io::stderr().is_terminal() && env::var_os("NO_COLOR").is_none();
    let all = match tock::policy::from_source(&src) {
        Ok(a) => a,
        Err(diags) => {
            for d in &diags {
                eprint!("{}", d.render(&shown, &src, color));
            }
            return FAILED;
        }
    };
    let formats: Vec<&str> = match flags.to.as_deref() {
        Some(f) => vec![f],
        None => vec!["cdp", "turnkey", "privy"],
    };
    let one = |a: &tock::policy::Allowance, f: &str| match f {
        "cdp" => tock::policy::cdp(a),
        "turnkey" => tock::policy::turnkey(a),
        _ => tock::policy::privy(a),
    };
    let indent = |s: &str| s.trim_end().replace('\n', "\n  ");
    if all.len() == 1 && formats.len() == 1 {
        print!("{}", one(&all[0], formats[0]));
    } else {
        let per = |a: &tock::policy::Allowance| {
            if formats.len() == 1 {
                indent(&one(a, formats[0]))
            } else {
                let parts: Vec<String> = formats
                    .iter()
                    .map(|f| format!("  \"{f}\": {}", indent(&indent(&one(a, f)))))
                    .collect();
                format!("{{\n{}\n}}", parts.join(",\n"))
            }
        };
        if all.len() == 1 {
            println!("{}", per(&all[0]));
        } else {
            let parts: Vec<String> = all
                .iter()
                .map(|a| format!("  \"{}\": {}", a.name, indent(&per(a))))
                .collect();
            println!("{{\n{}\n}}", parts.join(",\n"));
        }
    }
    for f in &formats {
        if let Some(n) = tock::policy::notes(f) {
            eprintln!("note ({f}): {n}");
        }
    }
    OK
}

/// `tock plain <path>`: a program from before December 2026 in today's words. Printed, or written back
/// with `--write`; a folder is always written back. Fails when a word is left for a person to rewrite.
fn cmd_plain(out: &Out, path: &Path, flags: &Flags) -> i32 {
    let mut files = vec![];
    if path.is_dir() {
        if !flags.write {
            eprintln!(
                "error: {} is a folder: add --write to rewrite every .shi in it",
                path.display()
            );
            return FAILED;
        }
        find_shi(path, &mut files);
    } else {
        files.push(path.to_path_buf());
    }
    let mut code = OK;
    for f in files {
        let shown = f.display().to_string();
        let read = fs::read_to_string(&f).map_err(|e| e.to_string());
        let (src, now) = match read.and_then(|src| tock::old::rewrite(&src).map(|now| (src, now))) {
            Ok(x) => x,
            Err(e) => {
                eprintln!("error: {shown}: {e}");
                code = FAILED;
                continue;
            }
        };
        if !flags.write {
            print!("{}", now.source);
        } else if now.source != src {
            if let Err(e) = fs::write(&f, &now.source) {
                eprintln!("error: can't write {shown}: {e}");
                code = FAILED;
                continue;
            }
            out.say(&format!("rewrote {shown}"));
        }
        for (old, new) in &now.renamed {
            eprintln!("note: {shown}: the account `{old}` is now `{new}`. A client that names it has to change too");
        }
        for d in &now.left {
            eprint!("{}", d.render(&shown, &src, stderr_color(out)));
            code = FAILED;
        }
    }
    code
}

fn lean_bin() -> String {
    std::env::var("LEAN")
        .or_else(|_| std::env::var("TOCK_LEAN"))
        .unwrap_or_else(|_| "lean".into())
}

/// `tock intent rules/x.intent`: prove the rule meets its intent and print the receipt; `--write` keeps
/// `rules/x/Intent.lean` and `rules/x/receipt.json`, `--locked` fails when they differ from this run.
fn cmd_intent(path: &str, flags: &Flags) -> i32 {
    let out = match tock::intent::run(Path::new("."), path, &lean_bin()) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: {e}");
            return FAILED;
        }
    };
    for v in &out.verdicts {
        eprintln!("{:<10} {}  ({}: {})", v.status, v.claim, v.theorem, v.by);
    }
    let dir = tock::intent::out_dir(path);
    let (lean, receipt) = (dir.join("Intent.lean"), dir.join("receipt.json"));
    if flags.locked {
        let same = std::fs::read_to_string(&lean).ok().as_deref() == Some(out.lean.as_str())
            && std::fs::read_to_string(&receipt).ok().as_deref() == Some(out.receipt.as_str());
        if !same {
            eprintln!(
                "error: {} or {} is stale: run `tock intent {path} --write`",
                lean.display(),
                receipt.display()
            );
            return FAILED;
        }
    } else if flags.write {
        if let Err(e) = std::fs::create_dir_all(&dir)
            .and_then(|_| std::fs::write(&lean, &out.lean))
            .and_then(|_| std::fs::write(&receipt, &out.receipt))
        {
            eprintln!("error: {e}");
            return FAILED;
        }
        eprintln!("wrote {} and {}", lean.display(), receipt.display());
    } else {
        print!("{}", out.receipt);
    }
    if out.meets() {
        OK
    } else {
        FAILED
    }
}

/// `tock evolve proposals`: every proposal through its gates. `--write` keeps proposals/ledger.json,
/// `--locked` fails when a verdict differs from the committed ledger.
fn cmd_evolve(dir: &str, flags: &Flags) -> i32 {
    let ledger = match tock::evolve::run(Path::new("."), dir, &lean_bin()) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("error: {e}");
            return FAILED;
        }
    };
    for e in &ledger.entries {
        eprintln!("{:<9} {}  {}", e.status, e.id, e.reason);
    }
    let file = Path::new(dir).join("ledger.json");
    if flags.locked {
        let old = std::fs::read_to_string(&file).unwrap_or_default();
        match tock::evolve::same_verdicts(&old, &ledger) {
            Ok(notes) => notes.iter().for_each(|n| eprintln!("note: {n}")),
            Err(e) => {
                eprintln!("error: {e}: run `tock evolve {dir} --write`");
                return FAILED;
            }
        }
        OK
    } else if flags.write {
        match std::fs::write(&file, ledger.json()) {
            Ok(()) => {
                eprintln!("wrote {}", file.display());
                OK
            }
            Err(e) => {
                eprintln!("error: {e}");
                FAILED
            }
        }
    } else {
        print!("{}", ledger.json());
        OK
    }
}
