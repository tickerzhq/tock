-- SPDX-License-Identifier: Apache-2.0
module

public import Proven.Exact
public import Proven.Certificate

/-! What a certificate of the witness checker asks Lean's kernel to compute. -/

@[expose] public section
namespace X86.Count
open Proven.Distance

/-- The witness checker compiles to these rows of bytes, by the fast compiler, which is proved to give what
`compile` gives. Its checks of the variables are `witness_ok`, proved once. -/
theorem witness_compiled {short : Nat} {rows : List Nat}
    (is : witness.fastOk.any (isBytes short 0 0 · rows) = true) : witness.compile = some (bytes short rows) := by
  refine witness.fastOk_eq witness_ok ?_
  cases made : witness.fastOk with
  | none => simp [made] at is
  | some file =>
    rw [made] at is
    exact congrArg some (isBytes_eq is)

/-- **Both theorems for one file.** If the witness checker compiles to `file`, then every fair run of `file` on
Linux prints `witness.run input`, and a 1 there means the rows of `input` commute with one another and some Pauli of
weight at most `2 * halfOf input + 1` is a logical operator for them. -/
theorem witness_file_verdict (file : List Byte) (made : witness.compile = some file) (input : List Byte) :
    AnswersWhenRun file input s!"{witness.run input}\n" ∧
      (witness.run input = 1 → Valid (rowsOf input) ∧
        ∃ p, Logical (rowsOf input) p ∧ p.weight ≤ 2 * halfOf input + 1) :=
  ⟨witness_correct file input made, witness_pass input⟩

end X86.Count
