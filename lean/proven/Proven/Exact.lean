-- SPDX-License-Identifier: Apache-2.0
module

public import Proven.WitnessCorrect

/-! The exact distance, from the two checkers.

The distance checker reads a certificate and the witness checker reads a witness. If the two start with the
same header and qubit lines (`SameCode`), they read the same rows. Then a 1 from each makes the distance of
those rows exactly `2 * t + 1`: no logical operator is lighter (the distance checker, `distance_pass`), and one
has that weight (the witness checker, `witness_pass`). -/

@[expose] public section
namespace X86.Count
open Proven.Distance

/-- The witness `b` has the header and the qubit lines of the certificate `a`: every word of the first
`qubits a + 1` lines. -/
def SameCode (a b : List Byte) : Prop := ∀ k j, k ≤ qubits a → wordOf b k j = wordOf a k j

theorem rowsAt_congr {n m : Nat} {W W' : Nat → Nat → Word}
    (h : ∀ i, i < n → W (i + 1) 0 = W' (i + 1) 0 ∧ W (i + 1) 1 = W' (i + 1) 1) : rowsAt n m W = rowsAt n m W' := by
  unfold rowsAt
  apply List.map_congr_left
  intro r _
  apply Proven.Distance.Pauli.ext' <;> intro i
  · show bit (W (i.val + 1) 1) r = bit (W' (i.val + 1) 1) r
    rw [(h i.val i.isLt).2]
  · show bit (W (i.val + 1) 0) r = bit (W' (i.val + 1) 0) r
    rw [(h i.val i.isLt).1]

theorem transport {n n' m t : Nat} (h : n = n') {W W' : Nat → Nat → Word}
    (agree : ∀ i, i < n → W (i + 1) 0 = W' (i + 1) 0 ∧ W (i + 1) 1 = W' (i + 1) 1) :
    (Valid (rowsAt n m W) ∧ ∃ p, Logical (rowsAt n m W) p ∧ p.weight ≤ t) →
      (Valid (rowsAt n' m W') ∧ ∃ p, Logical (rowsAt n' m W') p ∧ p.weight ≤ t) := by
  subst h
  rw [rowsAt_congr agree]
  exact id

/-- **The exact distance.** If the distance checker prints 1 for the certificate `a` and the witness checker prints
1 for the witness `b`, and `b` starts with the header and qubit lines of `a`, then the rows of `a` commute with one
another and their distance is exactly `2 * halfOf a + 1`. -/
theorem exact_distance (a b : List Byte) (ha : checker.run a = 1) (hb : witness.run b = 1) (same : SameCode a b) :
    Valid (rowsOf a) ∧ DistanceIs (rowsOf a) (2 * halfOf a + 1) := by
  have hq : qubits b = qubits a := by unfold qubits; rw [same 0 0 (Nat.zero_le _)]
  have hm : rowCount b = rowCount a := by unfold rowCount; rw [same 0 1 (Nat.zero_le _)]
  have ht : halfOf b = halfOf a := by unfold halfOf; rw [same 0 2 (Nat.zero_le _)]
  have w := witness_pass b hb
  rw [rowsOf_eq, hm, ht] at w
  have ⟨valid, p, lp, wp⟩ := transport (W' := wordOf a) hq (fun i hi =>
    ⟨same (i + 1) 0 (by rw [hq] at hi; omega), same (i + 1) 1 (by rw [hq] at hi; omega)⟩) w
  rw [← rowsOf_eq] at valid lp
  exact ⟨valid, exact_of_both (distance_pass a ha) lp wp⟩

end X86.Count
