```lean
/-
None of q1 to q12 is included, because none can be proved from the given
definitions. This is not a proof error that a rewrite would fix.

`go` is declared with `partial def`. Lean compiles such a function to run, but
the logic only sees an opaque constant of type
`List Char → List Int → List Int`. It has no defining equations, so `rfl`,
`simp [go]`, `unfold go`, `rw [go]` and `decide` cannot expand it.

Every statement has the form `run "..." l = refQ l`, and `run` unfolds to
`go "...".toList l`. The proof is stuck there, since nothing provable says what
`go` returns, not even that `go [] l = l`. `native_decide` does not help
either: the statements quantify over all lists, so they are not decidable by
evaluation.

To make proofs possible, change the definition of `go`: drop `partial` and
prove termination, with `termination_by p.length` and a lemma that
`(dots r).2.length ≤ r.length`. The equations of `go` would then be available,
and each program could be unfolded step by step and compared with its
reference.

As instructed, theorems that cannot be proved are left out.
-/
```