-- SPDX-License-Identifier: Apache-2.0
module

public import Proven.Distance

/-! What a distance certificate says, in core Lean, and the counting argument that a checker of it
leans on.

## The format

The input is lines that end with a newline byte (10), cut into words at single spaces (32).

```
n m t                     the qubits, the check rows and the half distance, in decimal
x z                       one line per qubit: the syndromes of X and of Z on it, as m bits
...
P s                       every Pauli of weight at most t: n letters of I X Y Z, then its syndrome
...
N                         how many there were
```

Bit `r` of a syndrome, counted from the left, is the check row `r`. So the syndrome of `X` on qubit
`i` says where row `r` has a `Z` or a `Y`, and the syndrome of `Z` where it has an `X` or a `Y`.
The Paulis come in strictly increasing order of their syndromes, read as binary numbers.

`lines`, `rowsOf` and `halfOf` are the whole meaning: what a checker that prints 1 promises is
`DistinctUpTo (rowsOf input) (halfOf input)`. They are what has to be trusted about the reader. -/

@[expose] public section
namespace Proven.Distance

abbrev Letter := BitVec 8
abbrev Word := List Letter

/-- The lines read so far, the words of the line being read and the word being read. -/
structure Split where
  done : List (List Word)
  line : List Word
  word : Word

def Split.read (s : Split) (b : Letter) : Split :=
  if b = 10#8 then ⟨s.done ++ [s.line ++ [s.word]], [], []⟩
  else if b = 32#8 then ⟨s.done, s.line ++ [s.word], []⟩
  else ⟨s.done, s.line, s.word ++ [b]⟩

def Split.start : Split := ⟨[], [], []⟩

/-- The lines of the input, each a list of words. What follows the last newline is a last line. -/
def lines (input : Word) : List (List Word) :=
  let s := input.foldl Split.read Split.start
  s.done ++ [s.line ++ [s.word]]

/-- Word `j` of line `k`, or nothing. -/
def wordOf (input : Word) (k j : Nat) : Word := ((lines input).getD k []).getD j []

def decimal (w : Word) : Nat := w.foldl (fun v b => 10 * v + (b.toNat - 48)) 0

/-- Whether letter `r` of a word is `1`. -/
def bit (w : Word) (r : Nat) : Bool := w.getD r 0#8 = 49#8

def qubits (input : Word) : Nat := decimal (wordOf input 0 0)
def rowCount (input : Word) : Nat := decimal (wordOf input 0 1)
def halfOf (input : Word) : Nat := decimal (wordOf input 0 2)

/-- Row `r` has an `X` on qubit `i` where bit `r` of the syndrome of `Z` on it is one, and a `Z`
where bit `r` of the syndrome of `X` is. -/
def rowsOf (input : Word) : List (Pauli (qubits input)) :=
  (List.range (rowCount input)).map fun r =>
    ⟨fun i => bit (wordOf input (i.val + 1) 1) r, fun i => bit (wordOf input (i.val + 1) 0) r⟩

/-! ## Counting Paulis -/

/-- How many Paulis on `k` qubits have weight at most `w`: the sum over `j ≤ w` of `C(k, j) 3^j`,
counted one qubit at a time. -/
def total : Nat → Nat → Nat
  | 0, _ => 1
  | _ + 1, 0 => 1
  | k + 1, w + 1 => total k (w + 1) + 3 * total k w

theorem total_pos : ∀ k w, 1 ≤ total k w
  | 0, _ => Nat.le_refl _
  | _ + 1, 0 => Nat.le_refl _
  | k + 1, w + 1 => by have := total_pos k (w + 1); simp only [total]; omega

theorem total_mono : ∀ k w, total k w ≤ total k (w + 1)
  | 0, _ => Nat.le_refl _
  | k + 1, 0 => by have := total_pos k 0; simp only [total]; omega
  | k + 1, w + 1 => by
    have := total_mono k (w + 1); have := total_mono k w
    simp only [total]; omega

namespace Pauli
variable {n : Nat}

/-- One more qubit, with `a` and `b` on it. -/
def snoc (p : Pauli n) (a b : Bool) : Pauli (n + 1) :=
  ⟨fun i => if h : i.val < n then p.x ⟨i, h⟩ else a, fun i => if h : i.val < n then p.z ⟨i, h⟩ else b⟩

/-- All but the last qubit. -/
def init (p : Pauli (n + 1)) : Pauli n := ⟨fun i => p.x i.castSucc, fun i => p.z i.castSucc⟩

theorem init_snoc (p : Pauli (n + 1)) : p.init.snoc (p.x (Fin.last n)) (p.z (Fin.last n)) = p := by
  apply ext' <;> intro i <;> simp only [snoc, init] <;> split
  · rfl
  · rename_i h; congr; exact Fin.ext (by simp; omega)
  · rfl
  · rename_i h; congr; exact Fin.ext (by simp; omega)

end Pauli

open Pauli

theorem count_congr (s s' : Nat → Bool) : ∀ k, (∀ i, i < k → s i = s' i) → count s k = count s' k
  | 0, _ => rfl
  | k + 1, h => by
    simp only [count]
    rw [count_congr s s' k (fun i hi => h i (by omega)), h k (by omega)]

theorem weight_succ {n : Nat} (p : Pauli (n + 1)) :
    p.weight = p.init.weight + if (p.x (Fin.last n) || p.z (Fin.last n)) then 1 else 0 := by
  simp only [weight, count]
  congr 1
  · apply count_congr
    intro i hi
    simp only [acts, init, hi, Nat.lt_succ_of_lt hi, dite_true]
    rfl
  · simp only [acts, Nat.lt_succ_self, dite_true]
    rfl

/-- Every Pauli on `n` qubits of weight at most `w`. -/
def upTo : (n : Nat) → Nat → List (Pauli n)
  | 0, _ => [one]
  | n + 1, w => (upTo n w).map (·.snoc false false) ++ match w with
    | 0 => []
    | w + 1 => (upTo n w).map (·.snoc true false) ++ (upTo n w).map (·.snoc false true) ++
        (upTo n w).map (·.snoc true true)

theorem length_upTo : ∀ n w, (upTo n w).length = total n w
  | 0, _ => rfl
  | n + 1, 0 => by simp only [upTo, List.length_append, List.length_map, length_upTo n 0]; cases n <;> rfl
  | n + 1, w + 1 => by
    simp only [upTo, List.length_append, List.length_map, length_upTo n, total]; omega

theorem mem_upTo : ∀ n w (p : Pauli n), p.weight ≤ w → p ∈ upTo n w
  | 0, _, p, _ => by
    have : p = one := ext' (fun i => i.elim0) (fun i => i.elim0)
    simp [upTo, this]
  | n + 1, w, p, small => by
    rw [weight_succ] at small
    rw [← init_snoc p]
    cases hx : p.x (Fin.last n) <;> cases hz : p.z (Fin.last n) <;> simp only [hx, hz] at small
    · exact List.mem_append_left _ (List.mem_map_of_mem (mem_upTo n w _ (by simpa using small)))
    all_goals
      cases w with
      | zero => simp at small
      | succ w =>
        have h := mem_upTo n w p.init (by simp at small; omega)
        refine List.mem_append_right _ ?_
        first
          | exact List.mem_append_left _ (List.mem_append_left _ (List.mem_map_of_mem h))
          | exact List.mem_append_left _ (List.mem_append_right _ (List.mem_map_of_mem h))
          | exact List.mem_append_right _ (List.mem_map_of_mem h)

/-- A list of distinct Paulis of weight at most `t`, as long as there are such Paulis, holds them
all. -/
theorem all_listed {n t : Nat} {L : List (Pauli n)} (nodup : L.Nodup) (small : ∀ p ∈ L, p.weight ≤ t)
    (full : L.length = total n t) (p : Pauli n) (hp : p.weight ≤ t) : p ∈ L := by
  classical
  apply Classical.byContradiction
  intro out
  have sub : L ⊆ (upTo n t).erase p := by
    intro q hq
    have ne : q ≠ p := fun h => out (h ▸ hq)
    exact (List.mem_erase_of_ne ne).2 (mem_upTo n t q (small q hq))
  have le := nodup.length_le_of_subset sub
  have inside := mem_upTo n t p hp
  rw [List.length_erase_of_mem inside, length_upTo] at le
  have := total_pos n t
  omega

theorem pairwise_ne {α} {R : α → α → Prop} {l : List α} (h : l.Pairwise R) :
    ∀ a ∈ l, ∀ b ∈ l, a ≠ b → R a b ∨ R b a := by
  induction h with
  | nil => simp
  | cons first _ ih =>
    intro a ha b hb ne
    simp only [List.mem_cons] at ha hb
    rcases ha with rfl | ha <;> rcases hb with rfl | hb
    · exact absurd rfl ne
    · exact .inl (first _ hb)
    · exact .inr (first _ ha)
    · exact ih a ha b hb ne

/-- The counting argument. Paulis of weight at most `t`, sorted strictly by a number that two Paulis
with the same syndrome share, as many as there are such Paulis, make every syndrome up to `t`
distinct. -/
theorem distinct_of_listed {n t : Nat} (rows : List (Pauli n)) (key : Pauli n → Nat) (L : List (Pauli n))
    (sorted : L.Pairwise (fun a b => key a < key b)) (small : ∀ p ∈ L, p.weight ≤ t)
    (full : L.length = total n t) (sound : ∀ p q, syndrome rows p = syndrome rows q → key p = key q) :
    DistinctUpTo rows t := by
  intro p q hp hq ne same
  have nodup : L.Nodup := sorted.imp fun lt eq => by subst eq; exact Nat.lt_irrefl _ lt
  have := pairwise_ne sorted p (all_listed nodup small full p hp) q (all_listed nodup small full q hq) ne
  have := sound p q same
  omega

/-! ## Syndromes as numbers -/

/-- The syndrome of `p`, where `vx i` and `vz i` are the syndromes of `X` and `Z` on qubit `i`. -/
def natSyn {n : Nat} (vx vz : Nat → Nat) (p : Pauli n) : Nat :=
  (List.finRange n).foldl (fun a i => a ^^^ ((if p.x i then vx i else 0) ^^^ (if p.z i then vz i else 0))) 0

theorem testBit_foldl {α} (g : α → Nat) (l : List α) (a : Nat) (j : Nat) :
    (l.foldl (fun acc i => acc ^^^ g i) a).testBit j = l.foldl (fun acc i => acc ^^ (g i).testBit j) (a.testBit j) := by
  induction l generalizing a with
  | nil => rfl
  | cons i l ih => simp only [List.foldl_cons, ih, Nat.testBit_xor]

theorem foldl_false {α} (g : α → Bool) (l : List α) (none : ∀ i ∈ l, g i = false) :
    l.foldl (fun acc i => acc ^^ g i) false = false := by
  induction l with
  | nil => rfl
  | cons i l ih =>
    simp only [List.foldl_cons, none i (by simp), Bool.xor_false]
    exact ih fun j hj => none j (by simp [hj])

theorem testBit_ite (c : Bool) (v j : Nat) : (if c then v else 0).testBit j = (c && v.testBit j) := by
  cases c <;> simp

def binary (w : Word) : Nat := w.foldl (fun v b => 2 * v + if b = 49#8 then 1 else 0) 0

theorem binary_snoc (w : Word) (b : Letter) : binary (w ++ [b]) = 2 * binary w + if b = 49#8 then 1 else 0 := by
  simp [binary, List.foldl_append]

theorem snoc_induction {P : Word → Prop} (nil : P []) (snoc : ∀ w b, P w → P (w ++ [b])) : ∀ w, P w := by
  intro w
  obtain ⟨l, rfl⟩ : ∃ l, w = l.reverse := ⟨w.reverse, by simp⟩
  induction l with
  | nil => exact nil
  | cons b l ih => rw [List.reverse_cons]; exact snoc _ _ ih

theorem binary_lt : ∀ w, binary w < 2 ^ w.length := by
  refine snoc_induction (by simp [binary]) fun w b ih => ?_
  rw [binary_snoc, List.length_append, List.length_singleton, Nat.pow_succ]
  split <;> omega

theorem testBit_binary : ∀ (w : Word) (j : Nat),
    (binary w).testBit j = (decide (j < w.length) && bit w (w.length - 1 - j)) := by
  refine snoc_induction (by intro j; simp [binary]) fun w b ih j => ?_
  rw [binary_snoc, List.length_append, List.length_singleton]
  cases j with
  | zero =>
    simp only [Nat.testBit_zero, Nat.zero_lt_succ, decide_true, Bool.true_and, Nat.add_sub_cancel, Nat.sub_zero,
      bit, List.getD_eq_getElem?_getD, List.getElem?_append_right (Nat.le_refl _), Nat.sub_self,
      List.getElem?_singleton]
    split <;> simp_all <;> omega
  | succ j =>
    rw [Nat.testBit_succ, show (2 * binary w + if b = 49#8 then 1 else 0) / 2 = binary w by split <;> omega, ih]
    by_cases h : j < w.length
    · have : w.length + 1 - 1 - (j + 1) = w.length - 1 - j := by omega
      simp only [h, decide_true, Bool.true_and, show j + 1 < w.length + 1 by omega, this, bit,
        List.getD_eq_getElem?_getD, List.getElem?_append_left (show w.length - 1 - j < w.length by omega)]
    · simp [h, show ¬ j + 1 < w.length + 1 by omega]

/-- If the syndromes of `X` and `Z` on every qubit are words of `m` bits, and row `r` is read from bit
`r` of them, two Paulis with the same syndrome have the same `natSyn`. -/
theorem natSyn_sound {n m : Nat} (xw zw : Nat → Word) (len : ∀ i, i < n → (xw i).length = m ∧ (zw i).length = m)
    (p q : Pauli n)
    (same : syndrome ((List.range m).map fun r => (⟨fun i => bit (zw i.val) r, fun i => bit (xw i.val) r⟩ : Pauli n)) p =
      syndrome ((List.range m).map fun r => (⟨fun i => bit (zw i.val) r, fun i => bit (xw i.val) r⟩ : Pauli n)) q) :
    natSyn (fun i => binary (xw i)) (fun i => binary (zw i)) p = natSyn (fun i => binary (xw i)) (fun i => binary (zw i)) q := by
  apply Nat.eq_of_testBit_eq
  intro j
  simp only [natSyn, testBit_foldl, Nat.zero_testBit, Nat.testBit_xor, testBit_ite, testBit_binary]
  by_cases hj : j < m
  · simp only [syndrome, List.map_map] at same
    have := (List.map_inj_left.mp same) (m - 1 - j) (List.mem_range.2 (by omega))
    simp only [Function.comp, omega] at this
    have key : ∀ (r : Pauli n), (List.finRange n).foldl (fun acc (i : Fin n) => acc ^^
        ((r.x i && (decide (j < (xw i.val).length) && bit (xw i.val) ((xw i.val).length - 1 - j))) ^^
          (r.z i && (decide (j < (zw i.val).length) && bit (zw i.val) ((zw i.val).length - 1 - j))))) false =
        (List.finRange n).foldl (fun acc (i : Fin n) => acc ^^
        ((r.x i && bit (xw i.val) (m - 1 - j)) ^^ (r.z i && bit (zw i.val) (m - 1 - j)))) false := by
      intro r
      congr 1
      funext acc i
      rw [(len i.val i.isLt).1, (len i.val i.isLt).2]
      simp [hj]
    rw [key p, key q]
    exact this
  · rw [foldl_false, foldl_false] <;> intro i _ <;> rw [(len i.val i.isLt).1, (len i.val i.isLt).2] <;> simp [hj]

end Proven.Distance
