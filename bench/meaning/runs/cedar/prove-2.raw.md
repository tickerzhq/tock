```lean
/-
All 12 theorems are left out, because none of them can be proved from the
definitions as given.

`run` calls `go`, and `go` and `parseTest` are declared with `partial def`.
Lean compiles such a function to an opaque constant: the kernel knows only its
type, and there are no equations for `go`. Nothing can unfold it, so `rfl`,
`simp [go]`, `unfold go` and `decide` all fail. Every statement q1 to q12 is
about the value of `go` on an arbitrary list, so each one is independent of
what Lean knows about `go`.

The only ways around this rely on trusting compiled code through a mismatched
implementation, which would not be a real proof, so I have not used them.

To make the theorems provable, change the definitions, not the proofs:
remove `partial` from `parseTest` and `go`, then either
  * put `partial_fixpoint` after each body (both are tail recursive), or
  * give `termination_by cs.length`, with lemmas showing that `number` and
    `parseTest` never return a longer remaining list.
Either change gives equations for `go` that a proof can rewrite with.
-/
```