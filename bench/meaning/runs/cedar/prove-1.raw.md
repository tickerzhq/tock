```lean
/-
None of q1 to q12 is included, because none can be proved from the definitions as given.

`go` and `parseTest` are declared `partial def`. Lean compiles them for execution, but in
the logic it adds each one only as an `opaque` constant (known to exist because the type is
inhabited). It generates no equation lemmas, and the kernel will not unfold the constant, so
`rfl`, `simp [go]`, `unfold go`, `decide` and similar tactics all fail.

For every theorem, `run "..." l` unfolds to `go "...".toList l` and stops there. Even
`go [] xs = xs` cannot be proved. Each theorem states a specific nontrivial value for an
opaque function, so it is independent of the definitions.

`native_decide` does not help: the statements quantify over all `l : List Int`, which has no
`Decidable` instance. Getting around that with a false `implemented_by` or an added axiom
would not be a real proof.

The statements do look true of the compiled program's behaviour. The obstacle is `partial`,
not the programs. To make them provable, define `parseTest` and `go` as total functions:
  * use `termination_by cs.length`, with lemmas that `number` and `parseTest` never return a
    longer remainder than their input, or
  * add a fuel argument, initially `cs.length + 1`, and recurse structurally on it.
Each program could then be unfolded symbolically, leaving ordinary list lemmas about
`map`, `filter`, `reverse`, `drop`, `mergeSort` and `foldl`.
-/
```