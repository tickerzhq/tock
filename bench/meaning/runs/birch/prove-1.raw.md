```lean
/-
None of q1 to q12 is included, because none can be proved from the definitions as given.

`go` is declared with `partial def`. Lean compiles it, but to the logic it is an opaque
constant of type `List Char → List Int → List Int`. It has no equation lemmas, and neither
`unfold`, `simp`, `rfl` nor `decide` can see its body. Even `go [] l = l` is unprovable.
Each theorem states a property of `run program l`, which is `go program.toList l`, so
each one depends on the missing equations.

`native_decide` does not help: the statements quantify over all lists, and it also adds an
axiom. Using `implemented_by` or `unsafe` to force a proof through would not be a real proof.

The statements do look true of the code as it executes. The obstacle is only the
`partial` keyword. To make them provable, change the definition of `go` in one of these ways:
  * drop `partial` and add `termination_by p.length`, with a lemma that
    `(dots r).2.length ≤ r.length` for the `decreasing_by` goals; or
  * give `go` a fuel argument and recurse structurally on it.
With either change, `go` has usable equations. Each theorem then reduces to list lemmas
about `map`, `filter`, `reverse`, `drop`, and the agreement of `sortAsc` with `mergeSort`.
-/
```