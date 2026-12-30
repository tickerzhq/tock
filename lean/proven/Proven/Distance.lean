-- SPDX-License-Identifier: Apache-2.0
module

/-! What it means for the check rows of a qubit stabilizer code to see every error of small weight,
in core Lean and nothing else.

A Pauli on `n` qubits is a pair of bit strings `x` and `z`, up to a phase. Two Paulis commute when
their symplectic product `omega` is false. The syndrome of a Pauli is its product with each check
row, and a Pauli is quiet when its syndrome is zero, that is when it commutes with every row.

`NoQuietPauli rows w` says no Pauli other than the identity, of weight at most `w`, is quiet. That
is the pure distance of the code being above `w`. The distance of a stabilizer code counts only the
quiet Paulis outside the stabilizer, so it is at least the pure distance: `NoQuietPauli rows (d - 1)`
gives distance at least `d`. A code whose stabilizer holds an element of weight below `d` (a
degenerate code) cannot pass this way, even when its distance is `d`.

`quiet_of_distinct` is the step a checker leans on: if all Paulis of weight at most `t` have distinct
syndromes, no Pauli other than the identity of weight at most `2 * t` is quiet. -/

@[expose] public section
namespace Proven.Distance

structure Pauli (n : Nat) where
  x : Fin n → Bool
  z : Fin n → Bool

namespace Pauli
variable {n : Nat}

theorem ext' {p q : Pauli n} (hx : ∀ i, p.x i = q.x i) (hz : ∀ i, p.z i = q.z i) : p = q := by
  cases p; cases q
  simp only [mk.injEq]
  exact ⟨funext hx, funext hz⟩

def one : Pauli n := ⟨fun _ => false, fun _ => false⟩

/-- The product, up to a phase. -/
def mul (p q : Pauli n) : Pauli n := ⟨fun i => p.x i ^^ q.x i, fun i => p.z i ^^ q.z i⟩

/-- Whether qubit `i`, counted as a natural number, is acted on. Past the last qubit, no. -/
def acts (p : Pauli n) (i : Nat) : Bool :=
  if h : i < n then p.x ⟨i, h⟩ || p.z ⟨i, h⟩ else false

/-- How many of the first `k` positions `s` holds. -/
def count (s : Nat → Bool) : Nat → Nat
  | 0 => 0
  | k + 1 => count s k + if s k then 1 else 0

/-- The number of qubits it acts on. -/
def weight (p : Pauli n) : Nat := count p.acts n

/-- The symplectic product: whether `p` and `q` anticommute. -/
def omega (p q : Pauli n) : Bool :=
  (List.finRange n).foldl (fun acc i => acc ^^ ((p.x i && q.z i) ^^ (p.z i && q.x i))) false

end Pauli

open Pauli

variable {n : Nat}

def syndrome (rows : List (Pauli n)) (p : Pauli n) : List Bool := rows.map (omega p)

def NoQuietPauli (rows : List (Pauli n)) (w : Nat) : Prop :=
  ∀ p, p ≠ one → p.weight ≤ w → syndrome rows p ≠ rows.map (fun _ => false)

def DistinctUpTo (rows : List (Pauli n)) (t : Nat) : Prop :=
  ∀ p q : Pauli n, p.weight ≤ t → q.weight ≤ t → p ≠ q → syndrome rows p ≠ syndrome rows q

/-! ## The product is linear -/

theorem foldl_xor {α} (h : α → Bool) (l : List α) (a : Bool) :
    l.foldl (fun acc i => acc ^^ h i) a = (a ^^ l.foldl (fun acc i => acc ^^ h i) false) := by
  induction l generalizing a with
  | nil => simp
  | cons i l ih =>
    simp only [List.foldl_cons]
    rw [ih, ih (false ^^ h i)]
    cases a <;> cases h i <;> simp

theorem foldl_xor_add {α} (f g : α → Bool) (l : List α) :
    l.foldl (fun acc i => acc ^^ (f i ^^ g i)) false =
      (l.foldl (fun acc i => acc ^^ f i) false ^^ l.foldl (fun acc i => acc ^^ g i) false) := by
  induction l with
  | nil => simp
  | cons i l ih =>
    simp only [List.foldl_cons]
    rw [foldl_xor _ l, foldl_xor (fun i => f i) l, foldl_xor (fun i => g i) l, ih]
    cases f i <;> cases g i <;> simp

theorem omega_mul (a b r : Pauli n) : omega (a.mul b) r = (omega a r ^^ omega b r) := by
  unfold omega
  rw [← foldl_xor_add]
  congr 1
  funext acc i
  simp only [mul]
  cases a.x i <;> cases b.x i <;> cases a.z i <;> cases b.z i <;> cases r.x i <;> cases r.z i <;> simp

theorem mul_self (a : Pauli n) : a.mul a = one :=
  ext' (fun i => by simp [mul, one]) (fun i => by simp [mul, one])

/-! ## Cutting a Pauli in two -/

/-- The part of `p` on the qubits before `k`. -/
def front (p : Pauli n) (k : Nat) : Pauli n :=
  ⟨fun i => decide (i.val < k) && p.x i, fun i => decide (i.val < k) && p.z i⟩

/-- The part of `p` on the qubits from `k` on. -/
def back (p : Pauli n) (k : Nat) : Pauli n :=
  ⟨fun i => !decide (i.val < k) && p.x i, fun i => !decide (i.val < k) && p.z i⟩

theorem front_mul_back (p : Pauli n) (k : Nat) : (front p k).mul (back p k) = p :=
  ext' (fun i => by simp only [mul, front, back]; cases decide (i.val < k) <;> simp)
    (fun i => by simp only [mul, front, back]; cases decide (i.val < k) <;> simp)

theorem acts_front (p : Pauli n) (k : Nat) :
    (front p k).acts = fun i => p.acts i && decide (i < k) := by
  funext i
  simp only [acts, front]
  split <;> cases decide (i < k) <;> simp

theorem acts_back (p : Pauli n) (k : Nat) :
    (back p k).acts = fun i => p.acts i && !decide (i < k) := by
  funext i
  simp only [acts, back]
  split <;> cases decide (i < k) <;> simp

theorem count_le_succ (s : Nat → Bool) (m : Nat) : count s (m + 1) ≤ count s m + 1 := by
  simp only [count]; split <;> omega

theorem count_below (s : Nat → Bool) (k : Nat) :
    ∀ m, count (fun i => s i && decide (i < k)) m = count s (min m k) := by
  intro m
  induction m with
  | zero => simp [count]
  | succ m ih =>
    simp only [count, ih]
    by_cases h : m < k
    · rw [Nat.min_eq_left (by omega), Nat.min_eq_left (by omega), count]
      simp [h]
    · rw [Nat.min_eq_right (by omega), Nat.min_eq_right (by omega)]
      simp [h]

theorem count_split (s : Nat → Bool) (k : Nat) : ∀ m,
    count (fun i => s i && decide (i < k)) m + count (fun i => s i && !decide (i < k)) m = count s m := by
  intro m
  induction m with
  | zero => rfl
  | succ m ih =>
    simp only [count]
    by_cases hs : s m = true <;> by_cases hk : m < k <;> simp [hs, hk] <;> omega

/-- A count that starts at zero and climbs by at most one passes every value below its end. -/
theorem passes (f : Nat → Nat) (zero : f 0 = 0) (step : ∀ k, f (k + 1) ≤ f k + 1) :
    ∀ N m, m ≤ f N → ∃ k, k ≤ N ∧ f k = m := by
  intro N
  induction N with
  | zero => intro m h; exact ⟨0, Nat.le_refl _, by omega⟩
  | succ N ih =>
    intro m h
    by_cases low : m ≤ f N
    · have ⟨k, hk, eq⟩ := ih m low
      exact ⟨k, by omega, eq⟩
    · have := step N
      exact ⟨N + 1, Nat.le_refl _, by omega⟩

/-- A Pauli of weight at most `s + t` is the product of one of weight at most `s` and one of weight at
most `t`. -/
theorem split (p : Pauli n) (s t : Nat) (small : p.weight ≤ s + t) :
    ∃ a b : Pauli n, a.mul b = p ∧ a.weight ≤ s ∧ b.weight ≤ t := by
  let f := fun k => (front p k).weight
  have fk : ∀ k, f k = count p.acts (min n k) := by
    intro k
    show count (front p k).acts n = _
    rw [acts_front, count_below]
  have zero : f 0 = 0 := by rw [fk]; simp [count]
  have step : ∀ k, f (k + 1) ≤ f k + 1 := by
    intro k
    rw [fk, fk]
    by_cases h : k < n
    · rw [Nat.min_eq_right (by omega), Nat.min_eq_right (by omega)]
      exact count_le_succ _ _
    · rw [Nat.min_eq_left (by omega), Nat.min_eq_left (by omega)]
      omega
  have whole : f n = p.weight := by rw [fk, Nat.min_self]; rfl
  have ⟨k, _, hk⟩ := passes f zero step n (min s p.weight) (by rw [whole]; exact Nat.min_le_right _ _)
  refine ⟨front p k, back p k, front_mul_back p k, ?_, ?_⟩
  · show f k ≤ s
    rw [hk]; exact Nat.min_le_left _ _
  · have sum := count_split p.acts k n
    have hf : count (fun i => p.acts i && decide (i < k)) n = min s p.weight := by
      rw [← hk]; show _ = count (front p k).acts n; rw [acts_front]
    show count (back p k).acts n ≤ t
    rw [acts_back]
    change _ = p.weight at sum
    omega

/-! ## The theorem -/

/-- If all Paulis of weight at most `t` have distinct syndromes, none other than the identity of weight
at most `2 * t` has the zero syndrome. -/
theorem quiet_of_distinct (rows : List (Pauli n)) (t : Nat) (h : DistinctUpTo rows t) :
    NoQuietPauli rows (2 * t) := by
  intro p notOne small quiet
  have ⟨a, b, prod, ha, hb⟩ := split p t t (by omega)
  apply h a b ha hb
  · intro same
    subst same
    exact notOne (prod ▸ mul_self a)
  · unfold syndrome at quiet ⊢
    rw [List.map_inj_left]
    intro r inside
    have := (List.map_inj_left.mp quiet) r inside
    rw [← prod, omega_mul] at this
    revert this
    cases omega a r <;> cases omega b r <;> simp

end Proven.Distance
