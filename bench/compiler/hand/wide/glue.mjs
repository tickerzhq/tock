// The lines of a harness that read one input and write one answer, made from the forms in schema.mjs. None of it is timed or counted as the program's length.
import { I, S } from "./schema.mjs";
const cap = (s) => s[0].toUpperCase() + s.slice(1), fields = (t) => Object.entries(t.fields);
/** Every record in a form, inner ones first. */
const records = (t, seen = new Map()) => { if (t.list || t.map || t.opt) records(t.list ?? t.map ?? t.opt, seen); else if (t.tuple) t.tuple.forEach((x) => records(x, seen)); else if (t.rec !== undefined) { for (const [, x] of fields(t)) records(x, seen); seen.set(t.rec, t); } return [...seen.values()]; };
const js = (q) => (t) => {
  // `rd` and `wr` for a language whose functions can be given to each other: q says how each form looks there.
  const rd = (t) => (t === I ? q.num : t === S ? q.text : t.list ? (q.nums && t.list === I ? q.nums : q.list(q.fn(rd(t.list), t.list))) : t.map ? q.map(q.fn(rd(t.map), t.map)) : t.opt ? q.opt(q.fn(rd(t.opt), t.opt), t.opt) : t.tuple ? q.tuple(t.tuple.map(rd)) : q.rec(t, fields(t).map(([k, x]) => [k, rd(x)])));
  return rd(t);
};
/** Statements that write `e`, for a language with blocks. */
const writer = (q) => {
  const wr = (t, e, d = 0) => {
    if (t === I) return [q.putNum(e)]; if (t === S) return [q.putText(e)];
    if (t.list) return [q.putNum(q.len(e, t.list)), ...q.each(`v${d}`, e, wr(t.list, `v${d}`, d + 1), t.list)];
    if (t.opt) return q.maybe(e, wr(t.opt, q.some(e, t.opt), d + 1), t.opt);
    if (t.tuple) return t.tuple.flatMap((x, i) => wr(x, q.at(e, i), d));
    return fields(t).flatMap(([k, x]) => wr(x, q.field(e, k, t), d));
  };
  return wr;
};
const pad = (ls, n) => ls.map((l) => " ".repeat(n) + l).join("\n");
const braces = (more) => writer({ putNum: (e) => `put(${e});`, putText: (e) => `put(${e});`, field: (e, k) => `${e}.${k}`, some: (e) => e, ...more });
const GLUE = {
  c([a, b]) {
    const rd = (t, e) => {
      if (t === I) return [`${e} = num();`]; if (t === S) return [`${e} = text();`];
      if (t.rec) return fields(t).flatMap(([k, x]) => part(x, `${e}.`, k));
      throw new Error("no such form in C");
    };
    let depth = 0;
    const many = (n, items, one) => { const i = `i${depth++}`, body = rd(one, `${items}[${i}]`); depth--; return [`${n} = num();`, `${items} = get(${n} * sizeof *${items});`, `for (long ${i} = 0; ${i} < ${n}; ${i}++) { ${body.join(" ")} }`]; };
    const part = (t, e, k) => t.list ? many(`${e}n_${k}`, `${e}${k}`, t.list) : t.map ? many(`${e}n_${k}`, `${e}${k}`, { rec: "Entry", fields: { key: S, value: t.map } }) : t.opt ? [`${e}${k} = NULL;`, `if (num()) { ${part(t.opt, e, k).join(" ")} }`] : rd(t, `${e}${k}`);
    const wr = (t, e, d = 0) => {
      if (t === I) return [`fprintf(f, "%ld\\n", (long)${e});`]; if (t === S) return [`fprintf(f, "%s\\n", ${e});`];
      return fields(t).flatMap(([k, x]) => x.list ? each(`${e}.n_${k}`, `${e}.${k}`, x.list, d) : x.opt ? [`if (${e}.${k} && *${e}.${k}) { ${["fprintf(f, \"1\\n\");", ...wr(x.opt, `${e}.${k}`, d)].join(" ")} } else fprintf(f, "0\\n");`] : wr(x, `${e}.${k}`, d));
    };
    const each = (n, items, one, d) => [`fprintf(f, "%ld\\n", (long)${n});`, `for (long j${d} = 0; j${d} < (long)${n}; j${d}++) { ${wr(one, `${items}[j${d}]`, d + 1).join(" ")} }`];
    const top = (t) => (t.list ? each("o->n", "o->items", t.list, 0) : t.opt ? [`if (!o->ok) { fprintf(f, "0\\n"); return; }`, `fprintf(f, "1\\n");`, ...top(t.opt)] : wr(t, "(*o)"));
    return `static void read_in(In *x) {\n${pad(a.list ? many("x->n", "x->items", a.list) : rd(a, "(*x)"), 2)}\n}\nstatic void write_out(FILE *f, const Out *o) {\n${pad(top(b), 2)}\n}`;
  },
  cpp([a, b]) {
    const rd = js({ num: "num()", text: "text()", fn: (e) => `[] { return ${e}; }`, list: (f) => `list(${f})`, map: (f) => `map(${f})`, opt: (f) => `opt(${f})`, rec: (t, fs) => `${t.rec}{${fs.map((x) => x[1]).join(", ")}}` })(a);
    const wr = braces({ len: (e) => `long(${e}.size())`, each: (v, e, body) => [`for (auto &${v} : ${e}) { ${body.join(" ")} }`], maybe: (e, body) => [`put(${e} ? 1L : 0L);`, `if (${e}) { ${body.join(" ")} }`], some: (e) => `(*${e})` });
    return `static auto read_in() { return ${rd}; }\nstatic void write_out(const auto &o) {\n${pad(wr(b, "o"), 2)}\n}`;
  },
  zig([a, b]) {
    const type = (t) => (t === I ? "i64" : t === S ? "[]const u8" : t.list ? `[]const ${type(t.list)}` : t.opt ? `?${type(t.opt)}` : `prog.${t.rec}`);
    const fns = [], name = (t) => (t === I ? "Num" : t === S ? "Text" : t.list ? `List${name(t.list)}` : t.map ? "Map" : t.opt ? `Opt${name(t.opt)}` : t.rec);
    const rd = (t) => {
      if (t === I) return "num()"; if (t === S) return "text()";
      const n = `read${name(t)}`, body = t.list ? [`const v = try a.alloc(${type(t.list)}, @intCast(num()));`, `for (v) |*x| x.* = ${rd(t.list)};`, "return v;"]
        : t.map ? ["var m: std.StringHashMap(i64) = .init(a);", "for (0..@intCast(num())) |_| {", "    const k = text();", "    try m.put(k, num());", "}", "return m;"]
        : t.opt ? [`return if (num() == 1) ${rd(t.opt)} else null;`] : ["return .{", ...fields(t).map(([k, x]) => `    .${k} = ${rd(x)},`), "};"];
      if (!fns.some((f) => f.includes(`fn ${n}(`))) fns.push(`fn ${n}() !${t.map ? "std.StringHashMap(i64)" : type(t)} {\n${pad(body, 4)}\n}`);
      return `try ${n}()`;
    };
    const top = rd(a), wr = writer({ putNum: (e) => `try put(gpa, ${e});`, putText: (e) => `try puts(gpa, ${e});`, field: (e, k) => `${e}.${k}`, len: (e) => `@intCast(${e}.len)`, each: (v, e, body) => [`for (${e}) |${v}| {`, ...body, "}"], maybe: (e, body) => [`try put(gpa, if (${e} == null) 0 else 1);`, `if (${e} != null) {`, ...body, "}"], some: (e) => `${e}.?` });
    return `${fns.join("\n")}\nfn read_in() !prog.In {\n    return ${top.replace("try ", "")};\n}\nfn write_out(gpa: Allocator, o: anytype) !void {\n${pad(wr(b, "o"), 4)}\n}`;
  },
  rust([a, b]) {
    const rd = js({ num: "num(l)", text: "text(l)", fn: (e) => `|l| ${e}`, list: (f) => `list(l, ${f})`, map: (f) => `map(l, ${f})`, opt: (f) => `opt(l, ${f})`, rec: (t, fs) => `${t.rec} { ${fs.map(([k, e]) => `${k}: ${e}`).join(", ")} }` })(a);
    const line = (e) => `writeln!(w, "{}", ${e}).unwrap();`, wr = writer({ putNum: line, putText: line, field: (e, k) => `${e}.${k}`, len: (e) => `${e}.len()`, each: (v, e, body) => [`for ${v} in ${e}.iter() {`, ...body, "}"], maybe: (e, body) => [`match &${e} {`, `    None => writeln!(w, "0").unwrap(),`, "    Some(some) => {", `        writeln!(w, "1").unwrap();`, ...body, "    }", "}"], some: () => "some" });
    const out = (t) => (t === I ? "i64" : t === S ? "&str" : t.list ? `Vec<${out(t.list)}>` : t.opt ? `Option<${out(t.opt)}>` : t.rec);
    return { READ: `    fn read_in(l: &mut Lines) -> In {\n        ${rd}\n    }`, write: (type) => `    pub fn write_out(w: &mut String, o: &${type}) {\n${pad(wr(b, "o"), 8)}\n    }` };
  },
  go([a, b]) {
    const type = (t) => (t === I ? "int" : t === S ? "string" : t.list ? `[]${type(t.list)}` : t.map ? "map[string]int" : t.opt ? type(t.opt) : t.rec);
    const rd = (t) => (t === I ? "num()" : t === S ? "text()" : t.list ? `list(func() ${type(t.list)} { return ${rd(t.list)} })` : t.map ? "dict(num)" : t.opt ? `func() ${type(t.opt)} { if num() == 0 { return nil }; return ${rd(t.opt)} }()` : `${t.rec}{${fields(t).map(([, x]) => rd(x)).join(", ")}}`);
    const wr = writer({ putNum: (e) => `put(${e})`, putText: (e) => `puts(${e})`, field: (e, k) => `${e}.${cap(k)}`, len: (e) => `len(${e})`, each: (v, e, body) => [`for _, ${v} := range ${e} {`, ...body, "}"], maybe: (e, body) => [`if ${e} == nil {`, "put(0)", "} else {", "put(1)", ...body, "}"], some: (e, t) => (t === S ? `*${e}` : e) });
    return `func readIn() In { return ${rd(a)} }\nfunc writeOut(o Out) {\n${pad(wr(b, "o"), 1)}\n}`;
  },
  swift([a, b]) {
    const rd = js({ num: "num()", text: "text()", fn: (e) => `{ ${e} }`, list: (f) => `list ${f}`, map: (f) => `dict ${f}`, opt: (f) => `opt ${f}`, rec: (t, fs) => `${t.rec}(${fs.map(([k, e]) => `${k}: ${e}`).join(", ")})` })(a);
    const wr = braces({ putNum: (e) => `put(${e})`, putText: (e) => `put(${e})`, len: (e) => `${e}.count`, each: (v, e, body) => [`for ${v} in ${e} {`, ...body, "}"], maybe: (e, body) => [`if let some = ${e} {`, "put(1)", ...body, "} else { put(0) }"], some: () => "some" });
    const type = (t) => (t === I ? "Int" : t === S ? "String" : t.list ? `[${type(t.list)}]` : t.opt ? `${type(t.opt)}?` : t.rec);
    return `func readIn() -> In { ${rd} }\nfunc writeOut(_ o: ${type(b)}) {\n${pad(wr(b, "o"), 2)}\n}`;
  },
  java([a, b]) {
    const type = (t) => (t === I ? "Long" : t === S ? "String" : t.list ? (t.list === I ? "long[]" : `List<${type(t.list)}>`) : t.opt ? type(t.opt) : `Prog.${t.rec}`);
    const rd = js({ num: "num()", text: "text()", nums: "nums()", fn: (e) => (e === "text()" ? "Main::text" : `() -> ${e}`), list: (f) => `list(${f})`, map: () => "map()", opt: (f) => `opt(${f})`, rec: (t, fs) => `new Prog.${t.rec}(${fs.map((x) => x[1]).join(", ")})` })(a);
    const wr = braces({ field: (e, k) => `${e}.${k}()`, len: (e, t) => (t === I ? `${e}.length` : `${e}.size()`), each: (v, e, body) => [`for (var ${v} : ${e}) { ${body.join(" ")} }`], maybe: (e, body) => [`put(${e} == null ? 0 : 1);`, `if (${e} != null) { ${body.join(" ")} }`] });
    return { GLUE: `  static ${type(a)} readIn() { return ${rd}; }\n  static void writeOut(${b === I ? "long" : type(b)} o) {\n${pad(wr(b, "o"), 4)}\n  }`, IN: type(a) };
  },
  csharp([a, b]) {
    const type = (t) => (t === I ? "long" : t === S ? "string" : t.list ? `List<${type(t.list)}>` : t.opt ? `${type(t.opt)}?` : `Prog.${t.rec}`);
    const rd = js({ num: "Num()", text: "Text()", fn: (e) => (/^\w+\(\)$/.test(e) ? e.slice(0, -2) : `() => ${e}`), list: (f) => `List(${f})`, map: (f) => `Map(${f})`, opt: (f) => `Opt(${f})`, rec: (t, fs) => `new Prog.${t.rec}(${fs.map((x) => x[1]).join(", ")})` })(a);
    const wr = writer({ putNum: (e) => `Put(${e});`, putText: (e) => `Put(${e});`, field: (e, k) => `${e}.${cap(k)}`, some: (e) => e, len: (e) => `${e}.Count`, each: (v, e, body) => [`foreach (var ${v} in ${e}) { ${body.join(" ")} }`], maybe: (e, body) => [`Put(${e} is null ? 0 : 1);`, `if (${e} is not null) { ${body.join(" ")} }`] });
    return { GLUE: `  static ${type(a)} ReadIn() => ${rd};\n  static void WriteOut(${type(b)} o) {\n${pad(wr(b, "o"), 4)}\n  }`, IN: type(a), OUT: type(b).replace(/\?$/, "") };
  },
  kotlin([a, b]) {
    const type = (t) => (t === I ? "Long" : t === S ? "String" : t.list ? (t.list === I ? "LongArray" : `List<${type(t.list)}>`) : t.opt ? `${type(t.opt)}?` : t.rec);
    const rd = js({ num: "num()", text: "text()", nums: "nums()", fn: (e) => `{ ${e} }`, list: (f) => `list ${f}`, map: (f) => `dict ${f}`, opt: (f) => `opt ${f}`, rec: (t, fs) => `${t.rec}(${fs.map((x) => x[1]).join(", ")})` })(a);
    const wr = braces({ putNum: (e) => `put(${e})`, putText: (e) => `put(${e})`, len: (e) => `${e}.size.toLong()`, each: (v, e, body) => [`for (${v} in ${e}) {`, ...body, "}"], maybe: (e, body) => [`put(if (${e} == null) 0L else 1L)`, `if (${e} != null) {`, ...body, "}"] });
    return { GLUE: `fun readIn(): ${type(a)} = ${rd}\nfun writeOut(o: ${type(b)}) {\n${pad(wr(b, "o"), 2)}\n}`, IN: type(a) };
  },
  nim([a, b]) {
    const rd = js({ num: "num()", text: "text()", fn: (e) => e, list: (f) => `list(${f})`, map: (f) => `dict(${f})`, opt: (f) => `opt(${f})`, rec: (t, fs) => `${t.rec}(${fs.map(([k, e]) => `${k}: ${e}`).join(", ")})` })(a);
    const inner = (body) => body.map((l) => `  ${l}`), wr = writer({ putNum: (e) => `put ${e}`, putText: (e) => `put ${e}`, field: (e, k) => `${e}.${k}`, len: (e) => `${e}.len`, each: (v, e, body) => [`for ${v} in ${e}:`, ...inner(body)], maybe: (e, body) => [`put(if ${e}.isSome: 1 else: 0)`, `if ${e}.isSome:`, ...inner(body)], some: (e) => `${e}.get` });
    return `proc readIn(): In = ${rd}\nproc writeOut(o: auto) =\n${pad(wr(b, "o"), 2)}`;
  },
  ocaml([a, b]) {
    let n = 0; const name = (t) => (t.rec === "In" ? "input" : t.rec.toLowerCase()); // `in` is a word of the language
    const rd = (t) => (t === I ? "num ()" : t === S ? "text ()" : t.list ? `array (fun () -> ${rd(t.list)})` : t.map ? "dict num" : t.opt ? `opt (fun () -> ${rd(t.opt)})` : (() => { const id = n++; return `(${fields(t).map(([k, x]) => `let ${k}${id} = ${rd(x)} in `).join("")}({ ${fields(t).map(([k]) => `${k} = ${k}${id}`).join("; ")} } : ${name(t)}))`; })());
    const wr = (t, e) => (t === I ? `put_num ${e}` : t === S ? `put_text ${e}` : t.list ? `put_list (fun x -> ${wr(t.list, "x")}) ${e}` : t.opt ? `put_opt (fun x -> ${wr(t.opt, "x")}) ${e}` : `(let y : ${name(t)} = ${e} in ${fields(t).map(([k, x]) => wr(x, `y.${k}`)).join("; ")})`);
    return `let read_in () = ${rd(a)}\nlet write_out o = ${wr(b, "o")}`;
  },
  haskell([a, b]) {
    const rd = (t) => (t === I ? "getNum" : t === S ? "getText" : t.list ? `list ${paren(rd(t.list))}` : t.map ? `dict ${paren(rd(t.map))}` : t.opt ? `opt ${paren(rd(t.opt))}` : `\\r -> ${t.rec} <$> ${fields(t).map(([, x]) => `${paren(rd(x))} r`).join(" <*> ")}`);
    const paren = (e) => (/^\w+$/.test(e) ? e : `(${e})`);
    let n = 0;
    const each = (t, num, text, list, opt, join) => { const go = (t) => (t === I ? num : t === S ? text : t.list ? `${list} ${paren(go(t.list))}` : t.opt ? `${opt} ${paren(go(t.opt))}` : (() => { const id = n++, ks = fields(t); return `\\(${t.rec} ${ks.map((_, i) => `a${id}x${i}`).join(" ")}) -> ${ks.map(([, x], i) => `${paren(go(x))} a${id}x${i}`).join(join)}`; })()); return go(t); };
    return `readIn = ${rd(a)}\nputOut = ${each(b, "putNum", "(: [])", "putList", "putOpt", " ++ ")}\ndoneOut = ${each(b, "(`seq` ())", "(`seq` ())", "allOf", "maybe ()", " `seq` ")}`;
  },
  julia([a, b]) {
    const rd = js({ num: "num(r)", text: "text(r)", fn: (e) => `r -> ${e}`, list: (f) => `list(${f}, r)`, map: (f) => `dict(${f}, r)`, opt: (f) => `opt(${f}, r)`, rec: (t, fs) => `${t.rec}(${fs.map((x) => x[1]).join(", ")})` })(a);
    const wr = writer({ putNum: (e) => `put(io, ${e})`, putText: (e) => `put(io, ${e})`, field: (e, k) => `${e}.${k}`, some: (e) => e, len: (e) => `length(${e})`, each: (v, e, body) => [`for ${v} in ${e}`, ...body, "end"], maybe: (e, body) => [`put(io, ${e} === nothing ? 0 : 1)`, `if ${e} !== nothing`, ...body, "end"] });
    return `read_in(r) = ${rd}\nfunction write_out(io, o)\n${pad(wr(b, "o"), 4)}\nend`;
  },
  elixir([a, b]) {
    let n = 0;
    const rd = (t) => { // The body of a function of `ls` that gives the value and the lines left.
      if (t === I) return "num(ls)"; if (t === S) return "text(ls)";
      if (t.list) return `list(ls, fn ls -> ${rd(t.list)} end)`; if (t.map) return "dict(ls, &num/1)"; if (t.opt) return `opt(ls, fn ls -> ${rd(t.opt)} end)`;
      const ks = t.tuple ? t.tuple.map((x, i) => [i, x]) : fields(t), id = n++, names = ks.map((_, i) => `x${id}_${i}`);
      return `(${ks.map(([, x], i) => `{${names[i]}, ls} = ${rd(x)}; `).join("")}{${t.tuple ? `[${names.join(", ")}]` : `%{${ks.map(([k], i) => `"${k}" => ${names[i]}`).join(", ")}}`}, ls})`;
    };
    const wr = (t, e) => { if (t === I || t === S) return `put(${e})`; const x = `y${n++}`; if (t.list) return `put_list(${e}, fn ${x} -> ${wr(t.list, x)} end)`; if (t.opt) return `case ${e} do nil -> put(0); ${x} -> [put(1), ${wr(t.opt, x)}] end`; if (t.tuple) { const ns = t.tuple.map(() => `y${n++}`); return `(fn [${ns.join(", ")}] -> [${t.tuple.map((u, i) => wr(u, ns[i])).join(", ")}] end).(${e})`; } return `[${fields(t).map(([k, u]) => wr(u, `Map.fetch!(${e}, "${k}")`)).join(", ")}]`; };
    return `defp read_in(ls), do: ${rd(a)}\n  defp write_out(o), do: (${wr(b, "o")})`;
  },
  blood([a, b], keep, source) {
    const type = (t) => (t === I ? "i64" : t === S ? "str" : t.list ? `Vec<${type(t.list)}>` : t.map ? "Map<str, i64>" : t.opt ? `Option<${type(t.opt)}>` : `prog.${t.rec}`);
    const fns = new Map(), name = (t) => (t === I ? "num" : t === S ? "text" : t.list ? `list_${name(t.list)}` : t.map ? "dict" : t.opt ? `opt_${name(t.opt)}` : t.rec.toLowerCase());
    const rd = (t) => {
      const n = t === a ? "read_in" : t === I || t === S ? name(t) : `read_${name(t)}`, call = `${n}(ls, mut at)`; if (t === I || t === S || fns.has(n)) return call;
      const body = t.list ? [`let v: ${type(t)} = []`, "for _ in 0..num(ls, mut at) {", `    v.push(${rd(t.list)})`, "}", "v"]
        : t.map ? ["let m: Map<str, i64> = Map.new()", "for _ in 0..num(ls, mut at) {", "    let k = text(ls, mut at)", "    m.insert(k, num(ls, mut at))", "}", "m"]
        : t.opt ? [`if num(ls, mut at) == 0 { return .None }`, `.Some(${rd(t.opt)})`] : [...fields(t).map(([k, x]) => `let its_${k} = ${rd(x)}${x === I && new RegExp(`\\b${k}: u64\\b`).test(source) ? ".to_u64()" : ""}`), `prog.${t.rec} { ${fields(t).map(([k]) => `${k}: its_${k}`).join(", ")} }`];
      fns.set(n, `fn ${n}(ls: Vec<str>, mut at: u64) -> ${type(t)} {\n${pad(body, 4)}\n}`); return call;
    };
    rd(a);
    const wr = writer({ putNum: (e) => `put(mut out, ${e})`, putText: (e) => `puts(mut out, ${e})`, field: (e, k) => `${e}.${k}`, len: (e) => `${e}.len().to_i64()`, each: (v, e, body) => [`for ${v} in ${e} {`, ...body, "}"], maybe: (e, body) => [`if ${e} is .Some(some) {`, "put(mut out, 1)", ...body, "} else {", "put(mut out, 0)", "}"], some: () => "some" });
    return { GLUE: `${[...fns.values()].join("\n")}\nfn write_out(mut out: str, o: ${type(b)}) {\n${pad(wr(b, "o"), 4)}\n}`, GIVEN: type(a), ANSWER: type(b), KEEP: keep.map((k) => `let _ = o${k && `.${k}`}.black_box()`).join("\n    ") };
  },
  mojo([a, b]) {
    const type = (t) => (t === I ? "Int" : t === S ? "String" : t.list ? `List[${type(t.list)}]` : t.map ? "Dict[String, Int]" : t.opt ? `Optional[${type(t.opt)}]` : t.rec);
    const fns = new Map(), name = (t) => (t === I ? "num" : t === S ? "text" : t.list ? `list_${name(t.list)}` : t.map ? "dict" : t.opt ? `opt_${name(t.opt)}` : t.rec.toLowerCase());
    const rd = (t) => {
      if (t === I) return "r.num()"; if (t === S) return "r.text()";
      const n = t === a ? "read_in" : `read_${name(t)}`; if (fns.has(n)) return `${n}(r)`;
      const body = t.list ? [`var v = ${type(t)}()`, "for _ in range(r.num()):", `    v.append(${rd(t.list)})`, "return v^"] : t.map ? ["var m = Dict[String, Int]()", "for _ in range(r.num()):", "    var k = r.text()", "    m[k] = r.num()", "return m^"]
        : t.opt ? ["if r.num() == 0:", "    return None", `return ${rd(t.opt)}`] : [...fields(t).map(([k, x]) => `var its_${k} = ${rd(x)}`), `return ${t.rec}(${fields(t).map(([k, x]) => `its_${k}${x === I ? "" : "^"}`).join(", ")})`];
      fns.set(n, `\n\ndef ${n}(mut r: Reader) raises -> ${type(t)}:\n${pad(body, 4)}`); return `${n}(r)`;
    };
    rd(a);
    const inner = (body) => body.map((l) => `    ${l}`), wr = writer({ putNum: (e) => `out += String(${e}) + "\\n"`, putText: (e) => `out += ${e} + "\\n"`, field: (e, k) => `${e}.${k}`, len: (e) => `len(${e})`, each: (v, e, body) => [`for ${v} in ${e}:`, ...inner(body)], maybe: (e, body) => [`out += "1\\n" if ${e} else "0\\n"`, `if ${e}:`, ...inner(body)], some: (e) => `${e}.value()` });
    return { GLUE: `${[...fns.values()].join("")}\n\n\ndef write_out(mut out: String, o: ${type(b)}):\n${pad(wr(b, "o"), 4)}`, IN: type(a) };
  },
  python([a, b]) {
    const rd = (t) => (t === I ? "num()" : t === S ? "text()" : t.list ? `[${rd(t.list)} for _ in range(num())]` : t.map ? "{text(): num() for _ in range(num())}" : t.opt ? `(${rd(t.opt)} if num() else None)` : t.tuple ? `[${t.tuple.map(rd).join(", ")}]` : `{${fields(t).map(([k, x]) => `"${k}": ${rd(x)}`).join(", ")}}`);
    const inner = (body) => body.map((l) => `    ${l}`), wr = writer({ putNum: (e) => `put(${e})`, putText: (e) => `put(${e})`, field: (e, k) => `${e}["${k}"]`, at: (e, i) => `${e}[${i}]`, some: (e) => e, len: (e) => `len(${e})`, each: (v, e, body) => [`for ${v} in ${e}:`, ...inner(body)], maybe: (e, body) => [`put(0 if ${e} is None else 1)`, `if ${e} is not None:`, ...inner(body)] });
    return `def read_in():\n    return ${rd(a)}\n\n\ndef write_out(o):\n${pad(wr(b, "o"), 4)}`;
  },
  ruby([a, b]) {
    const rd = (t) => (t === I ? "num" : t === S ? "text" : t.list ? `Array.new(num) { ${rd(t.list)} }` : t.map ? "Array.new(num) { [text, num] }.to_h" : t.opt ? `(num == 1 ? ${rd(t.opt)} : nil)` : t.tuple ? `[${t.tuple.map(rd).join(", ")}]` : `{ ${fields(t).map(([k, x]) => `"${k}" => ${rd(x)}`).join(", ")} }`);
    const wr = writer({ putNum: (e) => `put ${e}`, putText: (e) => `put ${e}`, field: (e, k) => `${e}["${k}"]`, at: (e, i) => `${e}[${i}]`, some: (e) => e, len: (e) => `${e}.size`, each: (v, e, body) => [`${e}.each do |${v}|`, ...body, "end"], maybe: (e, body) => [`put(${e}.nil? ? 0 : 1)`, `unless ${e}.nil?`, ...body, "end"] });
    return `def read_in = ${rd(a)}\n\ndef write_out(o)\n${pad(wr(b, "o"), 2)}\nend`;
  },
  php([a, b]) {
    const rd = (t) => (t === I ? "num()" : t === S ? "text()" : t.list ? `items(fn() => ${rd(t.list)})` : t.map ? "dict('num')" : t.opt ? `(num() === 1 ? ${rd(t.opt)} : null)` : t.tuple ? `[${t.tuple.map(rd).join(", ")}]` : `[${fields(t).map(([k, x]) => `'${k}' => ${rd(x)}`).join(", ")}]`);
    const wr = writer({ putNum: (e) => `put(${e});`, putText: (e) => `put(${e});`, field: (e, k) => `${e}['${k}']`, at: (e, i) => `${e}[${i}]`, some: (e) => e, len: (e) => `count(${e})`, each: (v, e, body) => [`foreach (${e} as $${v}) {`, ...body.map((l) => l.replaceAll(new RegExp(`(?<![$\\w])${v}\\b`, "g"), `$${v}`)), "}"], maybe: (e, body) => [`put(${e} === null ? 0 : 1);`, `if (${e} !== null) {`, ...body, "}"] });
    return `function read_in(): array { return ${rd(a)}; }\nfunction write_out(mixed $o): void\n{\n${pad(wr(b, "$o"), 4)}\n}`;
  },
  lua([a, b]) {
    const rd = (t) => (t === I ? "num()" : t === S ? "text()" : t.list ? `list(function() return ${rd(t.list)} end)` : t.map ? "dict(num)" : t.opt ? `(num() == 1 and ${rd(t.opt)} or nil)` : t.tuple ? `{ ${t.tuple.map(rd).join(", ")} }` : `{ ${fields(t).map(([k, x]) => `["${k}"] = ${rd(x)}`).join(", ")} }`);
    const wr = writer({ putNum: (e) => `put(${e})`, putText: (e) => `put(${e})`, field: (e, k) => `${e}["${k}"]`, at: (e, i) => `${e}[${i + 1}]`, some: (e) => e, len: (e) => `#${e}`, each: (v, e, body) => [`for _, ${v} in ipairs(${e}) do`, ...body, "end"], maybe: (e, body) => [`put(${e} == nil and 0 or 1)`, `if ${e} ~= nil then`, ...body, "end"] });
    return `local function read_in() return ${rd(a)} end\nlocal function write_out(o)\n${pad(wr(b, "o"), 2)}\nend`;
  },
  js([a, b]) {
    const rd = (t) => (t === I ? "num()" : t === S ? "text()" : t.list ? `list(() => ${rd(t.list)})` : t.map ? "dict(num)" : t.opt ? `(num() === 1 ? ${rd(t.opt)} : null)` : t.tuple ? `[${t.tuple.map(rd).join(", ")}]` : `({ ${fields(t).map(([k, x]) => `${k}: ${rd(x)}`).join(", ")} })`);
    const wr = braces({ at: (e, i) => `${e}[${i}]`, len: (e) => `${e}.length`, each: (v, e, body) => [`for (const ${v} of ${e}) { ${body.join(" ")} }`], maybe: (e, body) => [`put(${e} === null ? 0 : 1);`, `if (${e} !== null) { ${body.join(" ")} }`] });
    return `const readIn = () => (${rd(a)});\nconst writeOut = (o) => {\n${pad(wr(b, "o"), 2)}\n};`;
  },
};
export default GLUE;
