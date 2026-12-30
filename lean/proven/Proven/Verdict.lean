-- SPDX-License-Identifier: Apache-2.0
module

public import Proven.CheckerCorrect
public import Proven.Certificate

/-! What a certificate of the distance checker asks Lean's kernel to compute, and the theorem it gets. -/

@[expose] public section
namespace X86.Count
open Proven.Distance

/-- The checker compiles to these rows of bytes, by the fast compiler, which is proved to give what
`compile` gives. Its checks of the variables are `checker_ok`, proved once. -/
theorem checker_compiled {short : Nat} {rows : List Nat}
    (is : checker.fastOk.any (isBytes short 0 0 · rows) = true) : checker.compile = some (bytes short rows) := by
  refine checker.fastOk_eq checker_ok ?_
  cases made : checker.fastOk with
  | none => simp [made] at is
  | some file =>
    rw [made] at is
    exact congrArg some (isBytes_eq is)

/-- **Both theorems for one file.** If the checker compiles to `file`, then every fair run of `file` on Linux
prints `checker.run input`, and a 1 there means that every Pauli of weight at most `halfOf input` has its
own syndrome for the rows of `input`, so the code's distance is at least `2 * halfOf input + 1`. -/
theorem file_verdict (file : List Byte) (made : checker.compile = some file) (input : List Byte) :
    AnswersWhenRun file input s!"{checker.run input}\n" ∧
      (checker.run input = 1 → DistinctUpTo (rowsOf input) (halfOf input) ∧
        NoQuietPauli (rowsOf input) (2 * halfOf input)) :=
  ⟨checker_correct file input made, fun one => ⟨verdict_pass input one, distance_pass input one⟩⟩

end X86.Count
