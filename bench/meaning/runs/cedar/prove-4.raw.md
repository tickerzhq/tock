```lean
/-
None of q1 to q12 is included, because none of them can be proved from the
definitions as given.

`go` and `parseTest` are declared with `partial def`. Lean compiles their bodies
for running, but in the logic each one is an opaque constant: there are no
equation lemmas, and `rfl`, `simp`, `unfold` and `decide` cannot see the body.
Every statement q1 to q12 reduces to `go <chars> l = <reference>`, as `run_eq`
below shows. Nothing is provable about `go` beyond its type, so a proof would
have to work for every function of type `List Char → List Int → List Int`,
including the one that always returns `[]`. The statements fail for that one:
for example, `refQ1 []` is `[0]`.

This is a limit of the definitions, not a sign that the programs are wrong.
Reading the code by hand, all 12 programs appear to match their references.

To make the theorems provable, define `go` and `parseTest` without `partial`,
either by well-founded recursion on `cs.length` (with lemmas that `number` and
`parseTest` never return a longer list) or by structural recursion on a fuel
argument.
-/

theorem run_eq (p : String) (l : List Int) : run p l = go p.toList l := rfl
```