/-!
# When a check on a sum, a quotient or an index may be left out

A model of the rules in `bench/compiler/types.mjs` and `bench/compiler/compile.mjs`, in Lean 4 core
with no imports.

The language has whole numbers only and stops past 2^53 - 1, so the compiled program asks after each
sum whether it is still whole. The compiler gives every expression a bound `m` on how far its value is
from 0 and leaves the question out where the bound shows the answer.

Proved here, for the model:

* the bounds of `+ - *`, of taking the other sign, and of the smaller and the larger of two
  (`within_add`, `within_sub`, `within_mul`, `within_neg`, `within_min`, `within_max`), and that a
  value within a bound of at most 2^53 - 1 is not stopped (`not_stopped`);
* `a / b` and `a % b` for a whole `b` of at least 1: their bounds (`div_bound`, `div_neg_bound`,
  `mod_bound`), and that the nearest double to the exact quotient has the same whole number below it
  as the exact quotient, for every `a` under 2^53 (`double_below`, `double_below_neg`). The interpreter
  rounds the double down; the compiled program divides whole numbers;
* a number that goes round in a loop, a call or a list: if it started within `base` and each place that
  adds to it adds at most `by s` and is come by at most `n s` times, it stays within `base` and the sum
  of `by s * n s` over those places, however it was copied on the way (`run_bound`, `run_not_stopped`);
* how often one place can be come by (`passes`), from the three limits named there;
* what is left of `x` after as many of `v` as go into it, or fewer, lies between 0 and `x` (`share`,
  `share_within`), and a count up to the smaller of two is within the bound of either (`below_min`);
* the quotient rounded down from the one a processor rounds toward 0 (`floor_of_trunc`);
* an index with a bound below the length of the list is inside it (`index_inside`).

Not proved here: that the JavaScript applies these rules to the right expressions, that a place is
come by no more often than the three limits say, and that a processor's double division gives the
nearest double. `bench/compiler/check.mjs` holds compiled programs against the interpreter, with
numbers at the edge of each rule in `bench/compiler/cases.mjs`.
-/
namespace TockRanges

/-- The furthest a whole number of the language may be from 0. -/
def top : Int := 9007199254740991

def Within (v m : Int) : Prop := -m ≤ v ∧ v ≤ m

/-! ## Sums, differences and products -/

theorem within_add {a b m n : Int} (ha : Within a m) (hb : Within b n) : Within (a + b) (m + n) := by
  unfold Within at *; omega

theorem within_sub {a b m n : Int} (ha : Within a m) (hb : Within b n) : Within (a - b) (m + n) := by
  unfold Within at *; omega

theorem within_neg {a m : Int} (ha : Within a m) : Within (-a) m := by
  unfold Within at *; omega

theorem within_min {a b m n : Int} (ha : Within a m) (hb : Within b n) : Within (min a b) (max m n) := by
  unfold Within at *; omega

theorem within_max {a b m n : Int} (ha : Within a m) (hb : Within b n) : Within (max a b) (max m n) := by
  unfold Within at *; omega

theorem within_iff_natAbs {a : Int} {m : Nat} : Within a m ↔ a.natAbs ≤ m := by
  unfold Within; omega

theorem within_mul {a b : Int} {m n : Nat} (ha : Within a m) (hb : Within b n) :
    Within (a * b) ((m * n : Nat) : Int) := by
  rw [within_iff_natAbs] at *
  rw [Int.natAbs_mul]
  exact Nat.mul_le_mul ha hb

theorem within_mono {a m n : Int} (h : Within a m) (hmn : m ≤ n) : Within a n := by
  unfold Within at *; omega

/-- What the compiled program would ask. -/
def Stopped (v : Int) : Prop := v < -top ∨ top < v

theorem not_stopped {v m : Int} (h : Within v m) (hm : m ≤ top) : ¬ Stopped v := by
  unfold Within at h; unfold Stopped; omega

/-! ## Division by a whole number of at least 1 -/

theorem div_bound {a b : Nat} : a / b ≤ a := Nat.div_le_self a b

theorem mod_bound {a b : Int} (hb : 0 < b) : 0 ≤ a % b ∧ a % b < b :=
  ⟨Int.emod_nonneg a (by omega), Int.emod_lt_of_pos a hb⟩

theorem div_neg_bound {a b m : Int} (hb : 0 < b) (ha : Within a m) : Within (a / b) m := by
  unfold Within at *
  obtain ⟨h1, h2⟩ := ha
  have hm : 0 ≤ m := by omega
  constructor
  · rw [Int.le_ediv_iff_mul_le hb]
    have : m * 1 ≤ m * b := Int.mul_le_mul_of_nonneg_left (by omega) hm
    have e : -m * b = -(m * b) := Int.neg_mul m b
    omega
  · apply Int.ediv_le_of_le_mul hb
    have : m * 1 ≤ m * b := Int.mul_le_mul_of_nonneg_left (by omega) hm
    omega

/-- A quotient `a / b` that lies under the whole number `K` (`a < K * b`) is further from `K` than half
the way to the double before `K`, which is `2 ^ e / 2 ^ 53` below it when `2 ^ e < 2 * K`. So the double
nearest to the quotient is under `K` too. Both sides are multiplied by `2 ^ 54 * b`. -/
theorem double_below {a b K e : Nat} (ha : a < 2 ^ 53) (hb : 0 < b) (hK : a < K * b) (he : 2 ^ e < 2 * K) :
    b * 2 ^ e < 2 ^ 54 * (K * b - a) := by
  have h1 : b * 2 ^ e < b * (2 * K) := Nat.mul_lt_mul_of_pos_left he hb
  have h2 : b * (2 * K) = 2 * (K * b) := by
    rw [Nat.mul_comm b (2 * K), Nat.mul_assoc]
  omega

/-- The same under 0: `a` and `K` are how far the two are below it, and the quotient is beyond `K`. The
double after `K` is `2 ^ e / 2 ^ 53` further when `2 ^ e ≤ 2 * K`. -/
theorem double_below_neg {a b K e : Nat} (ha : a < 2 ^ 53) (hK : K * b < a) (he : 2 ^ e ≤ 2 * K) :
    b * 2 ^ e < 2 ^ 54 * (a - K * b) := by
  have h1 : b * 2 ^ e ≤ b * (2 * K) := Nat.mul_le_mul_left b he
  have h2 : b * (2 * K) = 2 * (K * b) := by
    rw [Nat.mul_comm b (2 * K), Nat.mul_assoc]
  omega

/-! ## Numbers that go round -/

/-- What the places in `on` can have added: `amount s` for each of the `n s` times. -/
def added (amount n : Nat → Nat) (on : Nat → Bool) : List Nat → Nat
  | [] => 0
  | s :: rest => (if on s then amount s * n s else 0) + added amount n on rest

theorem added_mono {amount n n' : Nat → Nat} {on on' : Nat → Bool} (hn : ∀ s, n s ≤ n' s)
    (hon : ∀ s, on s = true → on' s = true) (places : List Nat) :
    added amount n on places ≤ added amount n' on' places := by
  induction places with
  | nil => exact Nat.le_refl _
  | cons s rest ih =>
    unfold added
    have h := Nat.mul_le_mul_left (amount s) (hn s)
    cases h1 : on s with
    | false => simp; omega
    | true => have := hon s h1; simp [this]; omega

/-- One more time at `s`. -/
def tick (n : Nat → Nat) (s : Nat) : Nat → Nat := fun t => if t = s then n t + 1 else n t

theorem le_tick (n : Nat → Nat) (s t : Nat) : n t ≤ tick n s t := by
  unfold tick; split <;> omega

theorem added_tick {amount n : Nat → Nat} {on : Nat → Bool} {s : Nat} {places : List Nat}
    (hs : s ∈ places) (hon : on s = true) :
    added amount n on places + amount s ≤ added amount (tick n s) on places := by
  induction places with
  | nil => cases hs
  | cons t rest ih =>
    unfold added
    by_cases h : t = s
    · subst h
      have h1 : added amount n on rest ≤ added amount (tick n t) on rest :=
        added_mono (le_tick n t) (fun _ h => h) rest
      have h2 : tick n t t = n t + 1 := by unfold tick; simp
      rw [h2, hon, Nat.mul_add]
      simp; omega
    · have hr : s ∈ rest := by
        cases hs with
        | head => exact absurd rfl h
        | tail _ h => exact h
      have h1 := ih hr
      have h2 : tick n s t = n t := by unfold tick; simp [h]
      rw [h2]; omega

/-- A number somewhere in a running program, with the places its type says it may have come by. -/
structure Num where
  v : Int
  on : Nat → Bool

/-- A program as far as its numbers go: `n s` is how often place `s` was come by, `xs` is every number
there is, wherever it is kept. -/
inductive Run (places : List Nat) (amount : Nat → Nat) (base : Nat) : (Nat → Nat) → List Num → Prop where
  /-- Nothing has happened yet. -/
  | start : Run places amount base (fun _ => 0) []
  /-- A number that starts within the base: of the input, written out, or bounded some other way. -/
  | fresh {n xs} (x : Num) : Run places amount base n xs → Within x.v base → Run places amount base n (x :: xs)
  /-- A number is copied: to a name, into a list, to or from a function. Its new type may say more. -/
  | copy {n xs} (x : Num) (on : Nat → Bool) : Run places amount base n xs → x ∈ xs →
      (∀ s, x.on s = true → on s = true) → Run places amount base n (⟨x.v, on⟩ :: xs)
  /-- Place `s` adds something of at most `amount s` to a number, or takes it away. -/
  | add {n xs} (x : Num) (s : Nat) (d : Int) (on : Nat → Bool) : Run places amount base n xs → x ∈ xs →
      s ∈ places → Within d (amount s) → on s = true → (∀ t, x.on t = true → on t = true) →
      Run places amount base (tick n s) (⟨x.v + d, on⟩ :: xs)

theorem run_bound {places : List Nat} {amount : Nat → Nat} {base : Nat} {n : Nat → Nat} {xs : List Num}
    (h : Run places amount base n xs) :
    ∀ x ∈ xs, Within x.v ((base + added amount n x.on places : Nat) : Int) := by
  induction h with
  | start => intro x hx; cases hx
  | fresh x _ hx ih =>
    intro y hy
    cases hy with
    | head => exact within_mono hx (by omega)
    | tail _ hy => exact ih y hy
  | @copy n xs x on _ hx hon ih =>
    intro y hy
    cases hy with
    | head =>
      have h1 := ih x hx
      have h2 : added amount n x.on places ≤ added amount n on places :=
        added_mono (fun _ => Nat.le_refl _) hon places
      exact within_mono h1 (by simp only; omega)
    | tail _ hy => exact ih y hy
  | @add n xs x s d on _ hx hs hd hsn hon ih =>
    intro y hy
    cases hy with
    | head =>
      have h1 := ih x hx
      have h2 : added amount n x.on places ≤ added amount n on places :=
        added_mono (fun _ => Nat.le_refl _) hon places
      have h3 := added_tick (amount := amount) (n := n) hs hsn
      unfold Within at *
      simp only at *
      omega
    | tail _ hy =>
      have h1 := ih y hy
      have h2 : added amount n y.on places ≤ added amount (tick n s) y.on places :=
        added_mono (le_tick n s) (fun _ h => h) places
      exact within_mono h1 (by omega)

/-- If no place is come by more than `most` times, and what they may add in all that time stays whole,
then no number there ever is has to be asked. -/
theorem run_not_stopped {places : List Nat} {amount : Nat → Nat} {base most : Nat} {n : Nat → Nat}
    {xs : List Num} (h : Run places amount base n xs) (hn : ∀ s, n s ≤ most) {x : Num} (hx : x ∈ xs)
    (ht : ((base + added amount (fun _ => most) x.on places : Nat) : Int) ≤ top) : ¬ Stopped x.v := by
  have h1 := run_bound h x hx
  have h2 : added amount n x.on places ≤ added amount (fun _ => most) x.on places :=
    added_mono hn (fun _ h => h) places
  exact not_stopped (within_mono h1 (by omega)) ht

/-- The same for a run that is given `steps` steps: the compiler takes the next power of two (`passesOf`). -/
theorem passes_of {steps stepped ahead open_ most : Nat} (h1 : stepped ≤ steps) (h2 : ahead ≤ 8 * steps)
    (h3 : open_ ≤ 400 * 9000) (h4 : 9 * steps + 400 * 9000 ≤ most) : stepped + ahead + open_ ≤ most := by
  omega

/-- What the outside suites are given: 2 ^ 40 steps, so no place is come by more than 2 ^ 44 times. -/
theorem passes_outside {stepped ahead open_ : Nat} (h1 : stepped ≤ 2 ^ 40) (h2 : ahead ≤ 8 * 2 ^ 40)
    (h3 : open_ ≤ 400 * 9000) : stepped + ahead + open_ ≤ 2 ^ 44 :=
  passes_of h1 h2 h3 (by decide)

/-- How often one place can be come by: once for each of the 3,000,000 steps a program has, in passes of
loops that are paid for ahead at one step for eight, and in what each of at most 400 open calls has not
paid yet, 1,000 steps and one loop of up to 8,000 passes. A loop of at most 16 passes that does not ask
after its steps counts 16 times in `amount` instead. -/
theorem passes {stepped ahead open_ : Nat} (h1 : stepped ≤ 3000000) (h2 : ahead ≤ 8 * 3000000)
    (h3 : open_ ≤ 400 * 9000) : stepped + ahead + open_ ≤ 2 ^ 25 := by
  omega

/-! ## Sums that stay in a machine word

A sum, a difference or a product that is known to stay whole lies far inside 64 bits, so the compiler
may tell the machine that it does not go round (`plus`, `less` and `by` in rt.rs). -/

theorem in_a_word {v m : Int} (h : Within v m) (hm : m ≤ top) : -2 ^ 63 ≤ v ∧ v < 2 ^ 63 := by
  unfold Within at h; unfold top at hm; omega

/-! ## How often one number goes into another

`for k in range(x / v, -1, -1)` counts through how many of `v` go into `x`. Whatever the signs, `k * v`
is then no further from 0 than `x`, and `x - k * v`, what is left, lies between 0 and `x`: neither has
to be asked after. `/` rounds down, which is `Int.fdiv`. -/

theorem share {x v k : Int} (hk : 0 ≤ k) (hq : k ≤ x.fdiv v) (hv : v ≠ 0) :
    (0 ≤ k * v ∧ k * v ≤ x) ∨ (x ≤ k * v ∧ k * v ≤ 0) := by
  rcases Int.lt_or_gt_of_ne hv with h | h
  · right
    have hn : 0 < -v := by omega
    have e : x.fdiv v = (-x) / (-v) := by
      rw [← Int.neg_fdiv_neg x v, Int.fdiv_eq_ediv_of_nonneg _ (Int.le_of_lt hn)]
    have h1 : k * (-v) ≤ (-x) / (-v) * (-v) := Int.mul_le_mul_of_nonneg_right (e ▸ hq) (Int.le_of_lt hn)
    have h2 : (-x) / (-v) * (-v) ≤ -x := Int.ediv_mul_le _ (by omega)
    have h3 : 0 ≤ k * (-v) := Int.mul_nonneg hk (Int.le_of_lt hn)
    rw [Int.mul_neg] at h1 h3
    omega
  · left
    have e : x.fdiv v = x / v := Int.fdiv_eq_ediv_of_nonneg _ (Int.le_of_lt h)
    have h1 : k * v ≤ x / v * v := Int.mul_le_mul_of_nonneg_right (e ▸ hq) (Int.le_of_lt h)
    have h2 : x / v * v ≤ x := Int.ediv_mul_le _ hv
    have h3 : 0 ≤ k * v := Int.mul_nonneg hk (Int.le_of_lt h)
    omega

theorem share_within {x v k m : Int} (hx : Within x m) (hk : 0 ≤ k) (hq : k ≤ x.fdiv v) (hv : v ≠ 0) :
    Within (k * v) m ∧ Within (x - k * v) m ∧ (0 ≤ x → 0 ≤ x - k * v) := by
  have h := share hk hq hv
  generalize k * v = p at h
  unfold Within at *; omega

/-- A processor rounds a quotient toward 0. It is one too many exactly when something is left over and what is
left lies on the other side of 0 than the divisor (`floor_near` in rt.rs). -/
theorem floor_of_trunc {a b : Int} (hb : b ≠ 0) :
    a.fdiv b = a.tdiv b - (if a.tmod b ≠ 0 ∧ (a.tmod b < 0 ↔ ¬ b < 0) then 1 else 0) := by
  have h1 := Int.fdiv_eq_tdiv (a := a) (b := b)
  have h2 := Int.dvd_iff_tmod_eq_zero (a := b) (b := a)
  have h3 : 0 ≤ a → 0 ≤ a.tmod b := fun h => Int.tmod_nonneg b h
  have h4 : a ≤ 0 → a.tmod b ≤ 0 := fun h => by
    have := Int.tmod_nonneg b (a := -a) (by omega); rw [Int.neg_tmod] at this; omega
  rw [h1]; simp only [h2]
  generalize a.tmod b = r at *
  generalize a.tdiv b = q
  rcases Int.lt_or_gt_of_ne hb with h | h
  · rw [Int.sign_eq_neg_one_of_neg h]; split <;> split <;> (try split) <;> (try split) <;> omega
  · rw [Int.sign_eq_one_of_pos h]; split <;> split <;> (try split) <;> (try split) <;> omega

/-- A number from 0 up that is no more than the smaller of two is within the bound of either. -/
theorem below_min {k a b m n : Int} (hk : 0 ≤ k) (h : k ≤ min a b) (ha : Within a m) (hb : Within b n) :
    Within k (min m n) := by
  unfold Within at *; omega

/-! ## Places in a list -/

/-- A place that is not below 0 is inside exactly when it is less than the length: one question, not two. -/
theorem index_up {i len : Int} (hi : 0 ≤ i) : (0 ≤ i ∧ i < len) ↔ i < len := by
  omega

theorem index_inside {i m least len : Nat} (hi : i ≤ m) (hm : m < least) (hl : least ≤ len) : i < len := by
  omega

end TockRanges
