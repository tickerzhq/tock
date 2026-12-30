-- SPDX-License-Identifier: Apache-2.0
module

public import Proven.Distance

/-! What the distance of a qubit stabilizer code is, in core Lean, and the two facts that pin it down.

The stabilizer group, up to phases, is every product of check rows (`InGroup`). A Pauli is a logical operator
when it commutes with every row and is not in the group (`Logical`). The distance is the least weight of a
logical operator (`DistanceIs`). The rows of a code commute with one another (`Valid`); the facts below hold
for any rows, and `Valid` is what makes them a code.

`logical_of_witness` is the upper bound a certificate leans on: if `p` commutes with every row, and some `q`
commutes with every row and not with `p`, then `p` is not in the group, since every product of rows commutes
with `q`. So `p` is a logical operator and the distance is at most its weight. `lower_of_quiet` is the lower
bound that `quiet_of_distinct` gives, and `exact_of_both` puts the two together: no quiet Pauli up to `2 * t`
and a logical operator of weight at most `2 * t + 1` make the distance exactly `2 * t + 1`. -/

@[expose] public section
namespace Proven.Distance

open Pauli

variable {n : Nat}

/-- The stabilizer group, up to phases: the identity, and a row times a member. -/
inductive InGroup (rows : List (Pauli n)) : Pauli n → Prop
  | one : InGroup rows one
  | mul {r p : Pauli n} : r ∈ rows → InGroup rows p → InGroup rows (r.mul p)

/-- `p` commutes with every row: it is in the normalizer. -/
def Commutes (rows : List (Pauli n)) (p : Pauli n) : Prop := ∀ r ∈ rows, omega p r = false

/-- A logical operator: in the normalizer and not in the group. -/
def Logical (rows : List (Pauli n)) (p : Pauli n) : Prop := Commutes rows p ∧ ¬ InGroup rows p

/-- The rows commute with one another, so they are the check rows of a stabilizer code. -/
def Valid (rows : List (Pauli n)) : Prop := ∀ r ∈ rows, ∀ s ∈ rows, omega r s = false

/-- The distance is `d`: some logical operator has weight `d`, and none has less. -/
def DistanceIs (rows : List (Pauli n)) (d : Nat) : Prop :=
  (∃ p, Logical rows p ∧ p.weight = d) ∧ ∀ p, Logical rows p → d ≤ p.weight

theorem omega_comm (p q : Pauli n) : omega p q = omega q p := by
  unfold omega
  congr 1
  funext acc i
  cases p.x i <;> cases p.z i <;> cases q.x i <;> cases q.z i <;> simp

theorem omega_one (q : Pauli n) : omega one q = false := by
  unfold omega
  have f : (fun acc (i : Fin n) => acc ^^ ((one.x i && q.z i) ^^ (one.z i && q.x i))) = fun acc _ => acc := by
    funext acc i; simp [one]
  rw [f]
  have : ∀ (l : List (Fin n)) (a : Bool), l.foldl (fun acc _ => acc) a = a := by
    intro l; induction l with
    | nil => intro a; rfl
    | cons i l ih => intro a; exact ih a
  exact this _ false

/-- Every member of the group commutes with a Pauli that commutes with every row. -/
theorem group_commutes {rows : List (Pauli n)} {q : Pauli n} (hq : Commutes rows q) :
    ∀ {p}, InGroup rows p → omega p q = false := by
  intro p h
  induction h with
  | one => exact omega_one q
  | mul hr _ ih => rw [omega_mul, ih, omega_comm, hq _ hr]; rfl

/-- **The upper bound.** A Pauli in the normalizer that some other Pauli in the normalizer does not commute
with is a logical operator. -/
theorem logical_of_witness {rows : List (Pauli n)} {p q : Pauli n} (hp : Commutes rows p) (hq : Commutes rows q)
    (anti : omega p q = true) : Logical rows p := by
  refine ⟨hp, fun inside => ?_⟩
  have := group_commutes hq inside
  rw [anti] at this
  cases this

theorem commutes_of_syndrome {rows : List (Pauli n)} {p : Pauli n}
    (h : syndrome rows p = rows.map (fun _ => false)) : Commutes rows p := by
  intro r hr
  exact (List.map_inj_left.mp h) r hr

/-- **The lower bound.** With no quiet Pauli up to weight `w`, every logical operator is heavier than `w`. -/
theorem lower_of_quiet {rows : List (Pauli n)} {w : Nat} (h : NoQuietPauli rows w) :
    ∀ p, Logical rows p → w < p.weight := by
  intro p ⟨comm, out⟩
  apply Nat.lt_of_not_le
  intro small
  refine h p (fun eq => out (eq ▸ InGroup.one)) small ?_
  unfold syndrome
  rw [List.map_inj_left]
  exact comm

/-- **Both bounds.** No quiet Pauli up to `2 * t` and a logical operator of weight at most `2 * t + 1`: the
distance is exactly `2 * t + 1`. -/
theorem exact_of_both {rows : List (Pauli n)} {t : Nat} (low : NoQuietPauli rows (2 * t)) {p : Pauli n}
    (hp : Logical rows p) (light : p.weight ≤ 2 * t + 1) : DistanceIs rows (2 * t + 1) := by
  have := lower_of_quiet low p hp
  exact ⟨⟨p, hp, by omega⟩, fun q hq => lower_of_quiet low q hq⟩

end Proven.Distance
