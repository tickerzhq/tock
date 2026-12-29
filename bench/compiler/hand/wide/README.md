# The same algorithm, by hand, in every language that would install

[The five language run](../README.md) sets tock beside Rust, Blood, Go and TypeScript, on time alone. This one takes the same 14 tasks and the same
algorithms to the other languages people use, and measures more than time: how soon a program starts, how much memory it takes, how long it takes to build,
how much has to be shipped, how long it is to write, and what the language does about four common mistakes.

tock here is the experimental language of `bench/`, compiled through Rust. It is not the `.shi` language that the `tock` command compiles.
Its numbers here are not to be mixed with those of the five language run: that one has its own harness and its own timing.

<!-- made by wide.mjs readme: do not edit -->
<!-- end -->

## What each column is

- **Run.** Each program runs alone on every hidden input, some passes untimed first and then the timed ones. The table gives the middle one
  of three separate runs. One number for a language is the geometric mean of the 14 tasks.
- **Start.** A whole process that reads one input, answers it and ends, by the wall clock. The middle one of ten starts, after one that is not counted.
- **Memory.** The most resident memory that process had, as the system counts it. For a language with a runtime this is mostly the runtime.
- **Build.** One program from its source to what is run, with nothing kept from the last build. Standard libraries that come built with the tools stay built. tock builds its own runtime every time.
  "None" is a language that runs its source.
- **Program.** The bytes of the program, symbols taken out, with the lines that read inputs and write answers. For a language that runs its source it is the source.
- **With its runtime.** The same, and what else has to be on a plain Linux for it to run, from the last column of the versions table. C, libm and the other parts of the system's own C library are not counted for anybody.
- **Tokens and lines.** The program alone, without the harness and without comments, in o200k tokens and in lines that are not blank. Lines say little: people break them as their language's formatter does. Tokens are the fairer of the two.

No category was left out because of where tock came in it, and none was added for that reason. The script that works out the places (`ranks.mjs`) reads `wide.json` and nothing else.

## What may be unfair

- **One author.** An AI wrote every program in every language in a few hours, and none of them has been read by an expert in its language. It knows some of these languages far better than others.
  Expect a good programmer of Zig, Mojo, OCaml or Haskell to find something to improve. A better program is welcome, and would only have to pass `check`.
- **tock's compiler was worked on with these 14 tasks in view.** No other language had that. It knows nothing about any one task, but expect less of it on other programs.
- **One algorithm.** Where one program scans a list, all do. This suits languages with fast lists. An Elixir or Haskell programmer would often choose other steps: here they keep the steps and use the data structures of their language, so
  Haskell and Elixir use linked lists and trees where the others change a list in place.
- **C has no growing list and no map.** Its programs use arrays of a size known beforehand, which is faster than a growing list, and one small table shared by the programs that need it. Java and Kotlin use plain arrays where the size is known, for the same reason.
- **Python, PHP, Ruby and Lua** use what is built in where it does the same steps, such as counting a letter in a text. This helps them.
- **Input.** Languages with types get typed records, made before the clock starts. The others, and tock, read plain lists and maps. tock checks the kinds of its input while the clock runs.
  The other languages read lines of text and tock reads JSON, because its runtime reads nothing else. This is outside the clock in the run column and inside it for start and memory.
- **Letters.** The inputs are plain English letters. Languages differ in what a letter is, and none of these programs would treat accents or emoji the same way.
- **Checks.** Zig was built without its safety checks and C has none. Blood, Swift and Nim stop when a number grows too large, and pay for looking. Rust would too in a debug build. tock always looks, unless its compiler can show the number stays small.
- **Processors.** `blood build` and `zig build-exe` use every instruction of a newer processor without being asked. The others keep to the oldest 64-bit ones. All of them keep their own defaults here.
- **OCaml** was built with `-O3`, which its standard compiler accepts and ignores. The compiler that uses it, flambda, is a separate build and was not tried.
- **Warm-up.** Languages that make machine code while they run get 20,000 untimed passes, and the slow ones among them (PHP, Ruby, Elixir) 2,000, as does Python, which tunes itself while it runs. The others get a fifth of the timed ones. The table above shows what more passes give:
  where its last number is still well below the one before it, as for C#, a program that runs for longer may get faster than the run column says.
  In real use a program that answers one question and ends gets no warm-up at all: that is the start column.
- **Python** has a compiler that works while it runs, but it is off in the version its makers call stable, so it is off here. PyPy, GraalVM, TruffleRuby and Java compiled ahead of time were not tried.
- **Garbage.** Making the inputs leaves garbage, and a language that cleans up now and then may do so while the clock runs. LuaJIT, Ruby, Julia, Haskell and OCaml are asked to clean up just before it, because that made them faster in a test on a busy machine.
  In the same test Go and Bun got slower, and C#, Node and Elixir went both ways, so those five are left alone. For the rest it was not tried. Some languages clean up on another core. Only the wall clock is counted.
- **One shared machine and small tasks.** Nothing here is about large data, threads, files or networks, where some of these languages are at their best. Where two languages are close, call it even.

## Left out

- **Zero** ([zerolang.ai](https://zerolang.ai/docs)): its documentation says it "is a set of tools and conventions for writing machine code. It is not a programming language", and that no tool in it compiles.
  There is nothing to write the 14 programs in. Read on 2026-12-29.

## Where the tools came from

Each is the current stable release of its maker on 2026-12-29, not the package of an old distribution. They are looked for in `/opt/langs/<name>`, or in the folder that `LANGS` names.
Nothing of theirs is in this repository, and each keeps its own licence. The programs were written for this comparison and copied from nowhere.

| Tool | From |
|---|---|
| gcc | conda-forge, since the GNU project gives out source only |
| Zig | ziglang.org |
| Rust | static.rust-lang.org, by rustup |
| Blood | blood-lang.org, as in the five language run |
| Go | go.dev |
| Swift | download.swift.org |
| Nim | nim-lang.org |
| OCaml | caml.inria.fr, built from source |
| Haskell | GHC from downloads.haskell.org |
| Mojo | the package its makers put on PyPI |
| Java | OpenJDK from download.java.net |
| Kotlin | the compiler its makers put on Maven Central |
| C# | the .NET SDK from builds.dotnet.microsoft.com |
| Julia | julialang-s3.julialang.org |
| Node | nodejs.org |
| Bun | the package its makers put on npm |
| Lua | LuaJIT from luajit.org, built from source. It has no numbered releases, only a branch |
| PHP | php.net, built from source with OPcache and little else |
| Ruby | cache.ruby-lang.org, built from source with YJIT |
| Python | conda-forge, built with the optimizations its makers recommend |
| Elixir | builds.hex.pm, with Erlang/OTP from there too |

## Run it again

```sh
export BLOOD=/path/to/blood
node bench/compiler/hand/wide/wide.mjs all      # builds what changed, checks every answer, measures, writes wide.json and the numbers in this file
node bench/compiler/hand/wide/wide.mjs check c  # one language, or several, against every hidden input
node bench/compiler/hand/wide/wide.mjs warm     # how much more warm-up gives, writes warm.json
node bench/compiler/hand/wide/safety.mjs run    # the safety programs, writes safety.json
node bench/compiler/hand/wide/ranks.mjs         # the places in every category, one below the other
```

`all` can be stopped and started again: it goes on where it was. Built programs are kept in `target/wide` while their source, harness, tools and flags stay the same, so after a change to tock's compiler only tock is built
again, and then everything is timed again, since places only mean something within one timing. `FRESH=1` starts from nothing.
