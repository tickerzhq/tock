-- SPDX-License-Identifier: Apache-2.0
module

public import Proven.Checker

/-! The proof that a 1 from the checker means what `Proven/Code.lean` says. -/

@[expose] public section
namespace X86.Count
open Proven.Distance Proven.Distance.Pauli Expr Stmt

variable {env e : Env} {b : Letter}

set_option exponentiation.threshold 400

set_option hygiene false in
/-- `omega` without the hypotheses it trips on. -/
macro "om" : tactic => `(tactic| ((try clear rlisted) <;> (try clear pass) <;> (try clear w2) <;> (try clear w3) <;>
  (try clear rcols) <;> (try clear rhead0) <;> (try clear rsaved) <;> omega))

/-- `omega`, with the places of the words written out. -/
macro "ow" : tactic => `(tactic| ((try simp only [BIN, SYN, SAV, PRV, XT, ZT] at *) <;> omega))

/-! ## Words, one letter more -/

theorem decimal_snoc (w : Word) : decimal (w ++ [b]) = 10 * decimal w + (b.toNat - 48) := by
  simp [decimal, List.foldl_append]

theorem xorUpTo_succ (k : Nat) (g : Nat → Nat) : xorUpTo (k + 1) g = xorUpTo k g ^^^ g k := by
  simp [xorUpTo, List.range_succ, List.foldl_append]

theorem xorUpTo_congr (g g' : Nat → Nat) : ∀ k, (∀ i, i < k → g i = g' i) → xorUpTo k g = xorUpTo k g'
  | 0, _ => rfl
  | k + 1, h => by
    rw [xorUpTo_succ, xorUpTo_succ, xorUpTo_congr g g' k (fun i hi => h i (by omega)), h k (by omega)]

theorem getD_snoc_lt {w : Word} {i : Nat} {d : Letter} (h : i < w.length) : (w ++ [b]).getD i d = w.getD i d := by
  simp [List.getD_eq_getElem?_getD, List.getElem?_append_left h]

theorem getD_snoc_end {w : Word} {d : Letter} : (w ++ [b]).getD w.length d = b := by
  simp [List.getD_eq_getElem?_getD]

theorem wsyn_snoc (vx vz : Nat → Nat) (w : Word) :
    wsyn vx vz (w ++ [b]) = wsyn vx vz w ^^^ part vx vz b w.length := by
  unfold wsyn
  rw [List.length_append, List.length_singleton, xorUpTo_succ, getD_snoc_end]
  congr 1
  exact xorUpTo_congr _ _ _ fun i hi => by rw [getD_snoc_lt hi]

theorem heavy_snoc (w : Word) : heavy (w ++ [b]) = heavy w + if (xishB b || zishB b) then 1 else 0 := by
  unfold heavy
  rw [List.length_append, List.length_singleton, Pauli.count, getD_snoc_end]
  congr 1
  exact count_congr _ _ _ fun i hi => by rw [getD_snoc_lt hi]

theorem bv_eq {c : Nat} (small : c < 256) : b = BitVec.ofNat 8 c ↔ b.toNat = c := by
  constructor
  · rintro rfl; simp; omega
  · intro h; apply BitVec.eq_of_toNat_eq; simp [h]; omega

theorem binary_mod {w : Word} (h : w.length ≤ 310) : binary w % 2 ^ 310 = binary w := by
  have := binary_lt w
  have : 2 ^ w.length ≤ 2 ^ 310 := Nat.pow_le_pow_right (by omega) h
  exact Nat.mod_eq_of_lt (by omega)

/-! ## A Pauli read from a word -/

theorem foldl_fin (g : Nat → Nat) : ∀ n, (List.finRange n).foldl (fun a (i : Fin n) => a ^^^ g i.val) 0 = xorUpTo n g
  | 0 => rfl
  | n + 1 => by
    rw [List.finRange_succ_last, List.foldl_append, List.foldl_map, xorUpTo_succ]
    simp only [Fin.val_castSucc, Fin.val_last, List.foldl_cons, List.foldl_nil]
    rw [foldl_fin g n]

theorem wsyn_natSyn (vx vz : Nat → Nat) {n : Nat} (w : Word) (len : w.length = n) (small : n ≤ 256) :
    wsyn vx vz w = natSyn vx vz (pauliOf n w) := by
  have := foldl_fin (fun i => (if xishB (w.getD i 0#8) then vx i else 0) ^^^ (if zishB (w.getD i 0#8) then vz i else 0)) n
  unfold wsyn
  rw [show natSyn vx vz (pauliOf n w) = (List.finRange n).foldl (fun a (i : Fin n) =>
    a ^^^ ((if xishB (w.getD i.val 0#8) then vx i.val else 0) ^^^ (if zishB (w.getD i.val 0#8) then vz i.val else 0))) 0
    from rfl, this, len]
  apply xorUpTo_congr
  intro i hi
  simp only [part, Nat.min_eq_left (show i ≤ 255 by omega)]

theorem weight_pauliOf {n : Nat} (w : Word) (len : w.length = n) : (pauliOf n w).weight = heavy w := by
  unfold weight heavy
  rw [len]
  apply count_congr
  intro i hi
  simp [acts, hi, pauliOf]

theorem natSyn_congr {n : Nat} (vx vz vx' vz' : Nat → Nat) (h : ∀ i, i < n → vx i = vx' i ∧ vz i = vz' i)
    (p : Pauli n) : natSyn vx vz p = natSyn vx' vz' p := by
  unfold natSyn
  congr 1
  funext a i
  rw [(h i.val i.isLt).1, (h i.val i.isLt).2]

/-! ## Five words as one number -/

theorem pkF_congr {f g : Nat → Nat} : ∀ k, (∀ j, j < k → f j = g j) → pkF f k = pkF g k
  | 0, _ => rfl
  | k + 1, h => by simp only [pkF]; rw [pkF_congr k (fun j hj => h j (by omega)), h k (by omega)]

theorem xor_split {a b c d : Nat} (hc : c < 2 ^ 62) (hd : d < 2 ^ 62) :
    (a * 2 ^ 62 + c) ^^^ (b * 2 ^ 62 + d) = (a ^^^ b) * 2 ^ 62 + (c ^^^ d) := by
  apply Nat.eq_of_testBit_eq
  intro j
  rw [Nat.mul_comm a, Nat.mul_comm b, Nat.mul_comm (a ^^^ b), Nat.testBit_xor,
    Nat.testBit_two_pow_mul_add _ hc, Nat.testBit_two_pow_mul_add _ hd,
    Nat.testBit_two_pow_mul_add _ (Nat.xor_lt_two_pow hc hd)]
  split <;> simp [Nat.testBit_xor]

/-- Word by word, the exclusive or of two numbers. -/
theorem pkF_xor {f g h : Nat → Nat} : ∀ k, (∀ j, j < k → f j = g j ^^^ h j ∧ g j < 2 ^ 62 ∧ h j < 2 ^ 62) →
    pkF f k = pkF g k ^^^ pkF h k
  | 0, _ => by simp [pkF]
  | k + 1, hk => by
    have ⟨eq, lg, lh⟩ := hk k (by omega)
    simp only [pkF]
    rw [pkF_xor k (fun j hj => hk j (by omega)), eq, xor_split lg lh]

theorem pkF_sel (c : Bool) (f : Nat → Nat) : ∀ k, pkF (fun j => if c then f j else 0) k = if c then pkF f k else 0
  | 0 => by cases c <;> rfl
  | k + 1 => by simp only [pkF]; rw [pkF_sel c f k]; cases c <;> simp

theorem xor_lt62 {a b : Nat} (ha : a < 2 ^ 62) (hb : b < 2 ^ 62) : a ^^^ b < 2 ^ 62 := Nat.xor_lt_two_pow ha hb

theorem sel_lt62 {c : Bool} {a : Nat} (ha : a < 2 ^ 62) : (if c then a else 0) < 2 ^ 62 := by
  cases c <;> simp [ha]

theorem eval_sameE (a b : Nat) : ∀ k, (sameE a b k).eval env = if ∀ j, j < k → env (a + j) = env (b + j) then 1 else 0
  | 0 => by simp [sameE, Expr.eval]
  | k + 1 => by
    simp only [sameE, Expr.eval, eval_sameE a b k, eval_eqE, eval_V]
    by_cases h : ∀ j, j < k → env (a + j) = env (b + j)
    · by_cases hk : env (a + k) = env (b + k)
      · rw [if_pos h, if_pos (fun j hj => by
          rcases Nat.lt_succ_iff_lt_or_eq.1 hj with hj | rfl
          · exact h j hj
          · exact hk)]
        simp [hk]
      · rw [if_pos h, if_neg (fun all => hk (all k (by omega)))]
        simp [hk]
    · rw [if_neg h, if_neg (fun all => h fun j hj => all j (by omega))]
      simp

/-- A word-by-word comparison that holds means the numbers are in order. -/
theorem below_lt (a b : Nat) : ∀ k, (∀ j, j < k → env (a + j) < 2 ^ 62 ∧ env (b + j) < 2 ^ 62) →
    (belowE a b k).eval env ≠ 0 → pkF (fun j => env (a + j)) k < pkF (fun j => env (b + j)) k
  | 0, _, h => by simp [belowE, Expr.eval] at h
  | k + 1, hb, h => by
    have ⟨la, lb⟩ := hb k (by omega)
    simp only [belowE] at h
    rw [eval_anyOf2] at h
    simp only [pkF]
    by_cases hlt : (belowE a b k).eval env = 0
    · rw [hlt] at h
      simp only [Expr.eval, eval_sameE, eval_notE, eval_leE, eval_V] at h
      by_cases hs : ∀ j, j < k → env (a + j) = env (b + j)
      · rw [if_pos hs] at h
        rw [pkF_congr (f := fun j => env (a + j)) (g := fun j => env (b + j)) k hs]
        cases hc : Nat.ble (env (b + k)) (env (a + k)) <;> simp_all <;> omega
      · rw [if_neg hs] at h; simp at h
    · have := below_lt a b k (fun j hj => hb j (by omega)) hlt
      omega

/-! ## Statements -/

/-- No variable from `lo` on is written. -/
def Stmt.under (lo : Nat) : Stmt → Bool
  | .skip => true
  | .set j _ => j < lo
  | .seq a b => a.under lo && b.under lo
  | .ite _ a b => a.under lo && b.under lo
  | .setAt _ _ _ => false

theorem Stmt.run_under {lo : Nat} : ∀ {s : Stmt} {env : Env}, s.under lo = true → ∀ j, lo ≤ j → s.run env j = env j
  | .skip, _, _, _, _ => rfl
  | .set i e, env, h, j, hj => by
    simp only [Stmt.under, decide_eq_true_eq] at h
    simp [Stmt.run, Env.set, show j ≠ i by omega]
  | .seq a b, env, h, j, hj => by
    simp only [Stmt.under, Bool.and_eq_true] at h
    simp only [Stmt.run]; rw [Stmt.run_under h.2 j hj, Stmt.run_under h.1 j hj]
  | .ite e a b, env, h, j, hj => by
    simp only [Stmt.under, Bool.and_eq_true] at h
    simp only [Stmt.run]; split <;> simp [Stmt.run_under h.1 j hj, Stmt.run_under h.2 j hj]
  | .setAt _ _ _, _, h, _, _ => by simp [Stmt.under] at h

/-- Setting the variables from `d`, in turn, each to an expression that reads none of those set before it. -/
theorem run_each_set (d : Nat) (g : Nat → Expr) (e : Env) : ∀ n,
    (∀ k, k < n → ∀ E : Env, (∀ j, (j < d ∨ d + k ≤ j) → E j = e j) → (g k).eval E = (g k).eval e) →
    ∀ j, (each (fun k => set (d + k) (g k)) n).run e j = if d ≤ j ∧ j < d + n then (g (j - d)).eval e else e j
  | 0, _, j => by simp [each, Stmt.run]; omega
  | n + 1, reads, j => by
    have ih := run_each_set d g e n (fun k hk => reads k (by omega))
    have same : (g n).eval ((each (fun k => set (d + k) (g k)) n).run e) = (g n).eval e :=
      reads n (by omega) _ fun i hi => by rw [ih i, if_neg (by omega)]
    show ((each (fun k => set (d + k) (g k)) n).run e).set (d + n) ((g n).eval _) j = _
    rw [same]
    simp only [Env.set]
    by_cases hj : j = d + n
    · subst hj; simp
    · rw [if_neg hj, ih j]
      by_cases h1 : d ≤ j ∧ j < d + n
      · rw [if_pos h1, if_pos (by omega)]
      · rw [if_neg h1, if_neg (by omega)]

theorem dbl_chunk (c carry : Nat) (hc : c < 2 ^ 62) (hcar : carry ≤ 1) :
    (if 2 ^ 61 - c = 0 then 1 else 0) ≤ 1 ∧
    min (c * 2 - (if 2 ^ 61 - c = 0 then 1 else 0) * 2 ^ 62 + carry) top + (if 2 ^ 61 - c = 0 then 1 else 0) * 2 ^ 62 =
      c * 2 + carry ∧
    min (c * 2 - (if 2 ^ 61 - c = 0 then 1 else 0) * 2 ^ 62 + carry) top < 2 ^ 62 ∧
    ((if 2 ^ 61 - c = 0 then 1 else 0) = 0 → c < 2 ^ 61) := by
  by_cases h : 2 ^ 61 - c = 0 <;> simp only [h, if_true, if_false, top] <;> omega

/-- The words of the binary value, doubled with the letter taken in. -/
theorem pk_double (c : Nat → Nat) (bd : ∀ k, k < 5 → c k < 2 ^ 62) (bit : Nat) (b1 : bit ≤ 1) :
    pkF (fun k => min (c k * 2 - (if 2 ^ 61 - c k = 0 then 1 else 0) * 2 ^ 62 +
      (if k < 4 then (if 2 ^ 61 - c (k + 1) = 0 then 1 else 0) else bit)) top) 5 =
    (2 * pkF c 5 + bit) % 2 ^ 310 := by
  have ⟨a4, b4, c4, _⟩ := dbl_chunk (c 4) bit (bd 4 (by omega)) b1
  have ⟨a3, b3, c3, _⟩ := dbl_chunk (c 3) _ (bd 3 (by omega)) a4
  have ⟨a2, b2, c2, _⟩ := dbl_chunk (c 2) _ (bd 2 (by omega)) a3
  have ⟨a1, b1', c1, _⟩ := dbl_chunk (c 1) _ (bd 1 (by omega)) a2
  have ⟨a0, b0, c0, d0⟩ := dbl_chunk (c 0) _ (bd 0 (by omega)) a1
  have l1 := bd 1 (by omega); have l2 := bd 2 (by omega); have l3 := bd 3 (by omega); have l4 := bd 4 (by omega)
  simp only [pkF, show (0 : Nat) < 4 from by decide, show (1 : Nat) < 4 from by decide, show (2 : Nat) < 4 from by decide,
    show (3 : Nat) < 4 from by decide, show ¬ (4 : Nat) < 4 from by decide, if_true, if_false, Nat.zero_add,
    Nat.reduceAdd]
  generalize min (c 0 * 2 - (if 2 ^ 61 - c 0 = 0 then 1 else 0) * 2 ^ 62 + (if 2 ^ 61 - c 1 = 0 then 1 else 0)) top = x0 at *
  generalize min (c 1 * 2 - (if 2 ^ 61 - c 1 = 0 then 1 else 0) * 2 ^ 62 + (if 2 ^ 61 - c 2 = 0 then 1 else 0)) top = x1 at *
  generalize min (c 2 * 2 - (if 2 ^ 61 - c 2 = 0 then 1 else 0) * 2 ^ 62 + (if 2 ^ 61 - c 3 = 0 then 1 else 0)) top = x2 at *
  generalize min (c 3 * 2 - (if 2 ^ 61 - c 3 = 0 then 1 else 0) * 2 ^ 62 + (if 2 ^ 61 - c 4 = 0 then 1 else 0)) top = x3 at *
  generalize min (c 4 * 2 - (if 2 ^ 61 - c 4 = 0 then 1 else 0) * 2 ^ 62 + bit) top = x4 at *
  generalize (if 2 ^ 61 - c 0 = 0 then 1 else 0) = h0 at *
  generalize (if 2 ^ 61 - c 1 = 0 then 1 else 0) = h1 at *
  generalize (if 2 ^ 61 - c 2 = 0 then 1 else 0) = h2 at *
  generalize (if 2 ^ 61 - c 3 = 0 then 1 else 0) = h3 at *
  generalize (if 2 ^ 61 - c 4 = 0 then 1 else 0) = h4 at *
  have key : 2 * (((((0 * 2 ^ 62 + c 0) * 2 ^ 62 + c 1) * 2 ^ 62 + c 2) * 2 ^ 62 + c 3) * 2 ^ 62 + c 4) + bit =
      h0 * 2 ^ 310 + (((((0 * 2 ^ 62 + x0) * 2 ^ 62 + x1) * 2 ^ 62 + x2) * 2 ^ 62 + x3) * 2 ^ 62 + x4) := by omega
  rw [key, Nat.mul_comm h0, Nat.mul_add_mod, Nat.mod_eq_of_lt (by omega)]

/-! ## Bounds -/

theorem vars_length : checker.vars.length = 2608 := by
  show (headVars ++ List.replicate 2580 (0, top)).length = 2608
  rw [List.length_append, List.length_replicate]; rfl

/-- Every word of a syndrome or of the tables is below `2 ^ 62`. -/
theorem words_small (w : Within checker.vars.length checker.most env) : ∀ i, 28 ≤ i → i < 2608 → env i < 2 ^ 62 := by
  intro i lo hi
  have := w i (by rw [vars_length]; exact hi)
  rw [most_eq] at this
  simp only [mostF, if_neg (show ¬ i < 28 by omega), if_pos hi, top] at this
  omega

/-! ## One letter -/

theorem eval_synE (k : Nat) : (synE k).eval e = e (SYN + k) ^^^
    ((xish.eval e * e (XT + k + 5 * min (e 1) 255)) ^^^ (zish.eval e * e (ZT + k + 5 * min (e 1) 255))) := by
  simp [synE, Expr.eval, placeE]

theorem eval_binE (k : Nat) : (binE k).eval e = min (e (BIN + k) * 2 - (if 2 ^ 61 - e (BIN + k) = 0 then 1 else 0) * 2 ^ 62 +
    (if k < 4 then hiE (BIN + k + 1) else byteIs 49).eval e) top := by
  rfl

theorem xish_same {E : Env} (h : E 0 = e 0) : xish.eval E = xish.eval e := by
  simp only [xish, anyOf, List.foldr, Expr.eval, eval_byteIs, h]
theorem zish_same {E : Env} (h : E 0 = e 0) : zish.eval E = zish.eval e := by
  simp only [zish, anyOf, List.foldr, Expr.eval, eval_byteIs, h]
theorem pauliLetter_same {E : Env} (h : E 0 = e 0) : pauliLetter.eval E = pauliLetter.eval e := by
  simp only [pauliLetter, anyOf, List.foldr, Expr.eval, eval_byteIs, h]

theorem synE_reads : ∀ k, k < 5 → ∀ E : Env, (∀ j, (j < SYN ∨ SYN + k ≤ j) → E j = e j) →
    (synE k).eval E = (synE k).eval e := by
  intro k _ E h
  have h0 := h 0 (by ow)
  have h1 := h 1 (by ow)
  rw [eval_synE, eval_synE, xish_same h0, zish_same h0, h1, h (SYN + k) (by ow), h (XT + k + _) (by ow),
    h (ZT + k + _) (by ow)]

theorem binE_same {E : Env} (h : ∀ j, (j = 0 ∨ (BIN + 0 ≤ j ∧ j < BIN + 5)) → E j = e j) :
    ∀ k, k < 5 → (binE k).eval E = (binE k).eval e := by
  intro k hk
  have h0 := h 0 (Or.inl rfl)
  have hb := h (BIN + k) (Or.inr ⟨by omega, by omega⟩)
  by_cases h4 : k < 4
  · have hb1 := h (BIN + k + 1) (Or.inr ⟨by omega, by omega⟩)
    simp only [binE, h4, if_true, hiE, leE, Expr.eval, V, hb, hb1]; congr
  · simp only [binE, h4, if_false, hiE, leE, byteIs, eqE, Expr.eval, V, hb, h0]; congr

theorem binE_reads : ∀ k, k < 5 → ∀ E : Env, (∀ j, (j < BIN ∨ BIN + k ≤ j) → E j = e j) →
    (binE k).eval E = (binE k).eval e := by
  intro k hk E h
  have h0 := h 0 (Or.inl (by simp only [BIN]; omega))
  have hb := h (BIN + k) (Or.inr (by omega))
  by_cases h4 : k < 4
  · have hb1 := h (BIN + k + 1) (Or.inr (by omega))
    simp only [binE, h4, if_true, hiE, leE, Expr.eval, V, hb, hb1]; congr
  · simp only [binE, h4, if_false, hiE, leE, byteIs, eqE, Expr.eval, V, hb, h0]; congr

theorem onLetter_run (e : Env) :
    (∀ j, (j ≠ 1 ∧ j ≠ 2 ∧ j ≠ 5 ∧ j ≠ 6 ∧ (j < BIN ∨ SYN + 5 ≤ j)) → onLetter.run e j = e j) ∧
    onLetter.run e 1 = min (e 1 + 1) long ∧ onLetter.run e 2 = min (e 2 * 10 + (e 0 - 48)) big ∧
    onLetter.run e 5 = min (e 5 + (anyOf [xish, zish]).eval e) long ∧
    (∀ k, k < 5 → onLetter.run e (BIN + k) = (binE k).eval e) ∧
    (∀ k, k < 5 → onLetter.run e (SYN + k) = (synE k).eval e) := by
  have h1 : ∀ j, (each synWord 5).run e j = if SYN ≤ j ∧ j < SYN + 5 then (synE (j - SYN)).eval e else e j :=
    run_each_set SYN synE e 5 synE_reads
  generalize hE1 : (each synWord 5).run e = E1 at h1
  have a0 : E1 0 = e 0 := by rw [h1]; simp
  have hh : (anyOf [xish, zish]).eval E1 = (anyOf [xish, zish]).eval e := by
    simp only [anyOf, List.foldr, Expr.eval, xish_same a0, zish_same a0]
  have hp : pauliLetter.eval E1 = pauliLetter.eval e := pauliLetter_same a0
  generalize hE4 : (((E1.set 5 (min (E1 5 + (anyOf [xish, zish]).eval E1) long)).set 6
      (min (E1 6 + pauliLetter.eval E1) long)).set 2 (min (E1 2 * 10 + (E1 0 - 48)) big)) = E4
  have h4 : ∀ j, E4 j = if j = 2 then min (e 2 * 10 + (e 0 - 48)) big else if j = 6 then min (e 6 + pauliLetter.eval e) long
      else if j = 5 then min (e 5 + (anyOf [xish, zish]).eval e) long else E1 j := by
    intro j; rw [← hE4]; simp only [Env.set, hh, hp, a0, h1, SYN]; simp
  have h5 : ∀ j, (each binWord 5).run E4 j = if BIN ≤ j ∧ j < BIN + 5 then (binE (j - BIN)).eval E4 else E4 j :=
    run_each_set BIN binE E4 5 binE_reads
  have be : ∀ k, k < 5 → (binE k).eval E4 = (binE k).eval e := binE_same fun j hj => by
    rw [h4, h1]; simp only [BIN, SYN] at hj ⊢
    rw [if_neg (by omega), if_neg (by omega), if_neg (by omega), if_neg (by omega)]
  have run : onLetter.run e = ((each binWord 5).run E4).set 1 (min ((each binWord 5).run E4 1 + 1) long) := by
    rw [← hE4, ← hE1]; rfl
  rw [run]
  refine ⟨fun j hj => ?_, ?_, ?_, ?_, fun k hk => ?_, fun k hk => ?_⟩
  · simp only [Env.set, if_neg hj.1, h5, h4, h1]
    simp only [BIN, SYN] at hj ⊢
    rw [if_neg (by ow), if_neg hj.2.1, if_neg hj.2.2.2.1, if_neg hj.2.2.1, if_neg (by ow)]
  · simp only [Env.set, if_true, h5, h4, h1, BIN, SYN]; simp
  · simp only [Env.set, h5, h4, h1, BIN, SYN]; simp
  · simp only [Env.set, h5, h4, h1, BIN, SYN]; simp
  · simp only [Env.set, h5]
    rw [if_neg (by ow), if_pos (by ow), show BIN + k - BIN = k by omega, be k hk]
  · simp only [Env.set, h5, h4, h1]
    rw [if_neg (by ow), if_neg (by ow), if_neg (by ow), if_neg (by ow), if_neg (by ow),
      if_pos (by ow), show SYN + k - SYN = k by omega]

theorem bit_eval (hb : e 0 = b.toNat) : (byteIs 49).eval e = if b = 49#8 then 1 else 0 := by
  rw [eval_byteIs, hb]
  by_cases h : b.toNat = 49
  · rw [if_pos ((bv_eq (show 49 < 256 by omega)).2 h)]; simp [h]
  · rw [if_neg (fun q => h ((bv_eq (show 49 < 256 by omega)).1 q))]; simp [h]

theorem tab_same {E : Env} (h : ∀ j, 48 ≤ j → E j = e j) : tabX E = tabX e ∧ tabZ E = tabZ e := by
  constructor <;> funext i <;> simp (disch := ow) only [tabX, tabZ, pk, pkF, h]

theorem letter_ok {word : Word} {done line} (hb : e 0 = b.toNat) (nl : b.toNat ≠ 10) (sp : b.toNat ≠ 32)
    (bd : ∀ i, 28 ≤ i → i < 2608 → e i < 2 ^ 62) (w : WordOK e word) (r : Rest e done line) :
    WordOK (onByteStmt.run e) (word ++ [b]) ∧ Rest (onByteStmt.run e) done line := by
  have run : onByteStmt.run e = onLetter.run e := by
    simp [onByteStmt, Stmt.run, isNL, isSP, hb, nl, sp]
  rw [run]
  obtain ⟨same, r1, r2, r5, rb, rs⟩ := onLetter_run e
  refine ⟨?_, (Rest.congr fun j hj => same j (by unfold restVar at hj; ow)).2 r⟩
  have ⟨tx, tz⟩ := tab_same (E := onLetter.run e) (e := e) fun j hj => same j (by ow)
  obtain ⟨w1, w2, w3, w4, w5⟩ := w
  have small : b.toNat < 256 := b.isLt
  unfold WordOK
  rw [tx, tz, decimal_snoc, binary_snoc, wsyn_snoc, heavy_snoc, List.length_append, List.length_singleton]
  refine ⟨by rw [r1, w1]; simp only [long]; omega, by rw [r2, w2, hb]; generalize big = B; omega, ?_, ?_, ?_⟩
  · unfold pk
    rw [pkF_congr 5 (fun k hk => rb k hk)]
    have bit := bit_eval hb
    have eq : pkF (fun k => (binE k).eval e) 5 = pkF (fun k => min (e (BIN + k) * 2 -
        (if 2 ^ 61 - e (BIN + k) = 0 then 1 else 0) * 2 ^ 62 +
        (if k < 4 then (if 2 ^ 61 - e (BIN + (k + 1)) = 0 then 1 else 0) else (if b = 49#8 then 1 else 0))) top) 5 :=
      pkF_congr 5 fun k hk => by
        rw [eval_binE]
        by_cases h4 : k < 4
        · simp only [h4, if_true, hiE, leE, Expr.eval, V, Nat.add_assoc]; congr
        · simp only [h4, if_false, bit]
    rw [eq, pk_double (fun k => e (BIN + k)) (fun k hk => bd _ (by ow) (by ow)) _ (by split <;> omega)]
    have p3 : pkF (fun k => e (BIN + k)) 5 = binary word % 2 ^ 310 := w3
    rw [p3]
    split <;> omega
  · have m1 : min (e 1) 255 = min word.length 255 := by rw [w1]; simp only [long]; omega
    have hx := eval_xish (env := e) hb
    have hz := eval_zish (env := e) hb
    unfold pk
    rw [pkF_congr 5 (fun k hk => rs k hk)]
    have step : ∀ k, k < 5 → (synE k).eval e = e (SYN + k) ^^^
        ((if xishB b then e (XT + 5 * min word.length 255 + k) else 0) ^^^
          (if zishB b then e (ZT + 5 * min word.length 255 + k) else 0)) := by
      intro k _
      rw [eval_synE, hx, hz, ite_mul, ite_mul, m1, show XT + k + 5 * min word.length 255 = XT + 5 * min word.length 255 + k by
        omega, show ZT + k + 5 * min word.length 255 = ZT + 5 * min word.length 255 + k by omega]
    have m256 : min word.length 255 < 256 := by omega
    have bx : ∀ k, k < 5 → e (XT + 5 * min word.length 255 + k) < 2 ^ 62 := fun k hk => bd _ (by ow) (by ow)
    have bz : ∀ k, k < 5 → e (ZT + 5 * min word.length 255 + k) < 2 ^ 62 := fun k hk => bd _ (by ow) (by ow)
    rw [pkF_xor (g := fun k => e (SYN + k)) 5 (fun k hk => ⟨step k hk, bd _ (by ow) (by ow),
      xor_lt62 (sel_lt62 (bx k hk)) (sel_lt62 (bz k hk))⟩)]
    rw [pkF_xor (g := fun k => if xishB b then e (XT + 5 * min word.length 255 + k) else 0)
      (h := fun k => if zishB b then e (ZT + 5 * min word.length 255 + k) else 0) 5
      (fun k hk => ⟨rfl, sel_lt62 (bx k hk), sel_lt62 (bz k hk)⟩)]
    rw [pkF_sel, pkF_sel]
    have p4 : pkF (fun k => e (SYN + k)) 5 = wsyn (tabX e) (tabZ e) word := w4
    rw [p4]
    simp only [part, tabX, tabZ, if_pos m256, pk]
  · rw [r5, w5, eval_heavy hb]
    simp only [long]
    split <;> omega

/-! ## The end of a word -/

@[simp] theorem ite_one_zero {p : Prop} [Decidable p] : ((if p then 1 else 0) = 0) ↔ ¬p := by
  by_cases h : p <;> simp [h]

theorem run_yes {c : Expr} {a b : Stmt} {env : Env} (h : c.eval env ≠ 0) : (ite c a b).run env = a.run env := by
  simp [Stmt.run, h]
theorem run_no {c : Expr} {a b : Stmt} {env : Env} (h : c.eval env = 0) : (ite c a b).run env = b.run env := by
  simp [Stmt.run, h]

@[simp] theorem pk_set_out {X : Env} {j v base : Nat} (h : j < base ∨ base + 5 ≤ j) : pk (X.set j v) base = pk X base := by
  simp only [pk, pkF, Env.set]
  rw [if_neg (by omega), if_neg (by omega), if_neg (by omega), if_neg (by omega), if_neg (by omega)]

@[simp] theorem pk_set_PRV {X : Env} {j v : Nat} (h : j < 43 ∨ 48 ≤ j) : pk (X.set j v) PRV = pk X PRV :=
  pk_set_out (by ow)
@[simp] theorem pk_set_SAV {X : Env} {j v : Nat} (h : j < 38 ∨ 43 ≤ j) : pk (X.set j v) SAV = pk X SAV :=
  pk_set_out (by ow)

theorem tab_low {X : Env} {j v : Nat} (h : j < 48) : tabX (X.set j v) = tabX X ∧ tabZ (X.set j v) = tabZ X :=
  tab_same fun i hi => by simp [Env.set]; omega

@[simp] theorem tabX_low {X : Env} {j v : Nat} (h : j < 48) : tabX (X.set j v) = tabX X := (tab_low h).1
@[simp] theorem tabZ_low {X : Env} {j v : Nat} (h : j < 48) : tabZ (X.set j v) = tabZ X := (tab_low h).2

theorem run_copy (d s : Nat) (h : s + 5 ≤ d ∨ d + 5 ≤ s) (X : Env) (j : Nat) :
    (copy d s).run X j = if d ≤ j ∧ j < d + 5 then X (s + (j - d)) else X j := by
  have := run_each_set d (fun k => V (s + k)) X 5 (fun k _ E hE => hE (s + k) (by omega)) j
  simpa [copy] using this

theorem run_clearWords (d : Nat) (X : Env) (j : Nat) : (clear d).run X j = if d ≤ j ∧ j < d + 5 then 0 else X j := by
  have := run_each_set d (fun _ => const 0) X 5 (fun _ _ _ _ => rfl) j
  simpa [clear, Expr.eval] using this

theorem reset_run (X : Env) (j : Nat) :
    reset.run X j = if j = 1 ∨ j = 2 ∨ j = 5 ∨ j = 6 ∨ (BIN ≤ j ∧ j < SYN + 5) then 0 else X j := by
  show (((((X.set 1 0).set 2 0) |> (clear BIN).run |> (clear SYN).run).set 5 0).set 6 0) j = _
  simp only [Env.set, Expr.eval, run_clearWords, BIN, SYN]
  by_cases h1 : j = 1 <;> by_cases h2 : j = 2 <;> by_cases h5 : j = 5 <;> by_cases h6 : j = 6 <;> simp [h1, h2, h5, h6] <;>
    (try split) <;> (try split) <;> (try split) <;> omega

theorem wordOK_reset (X : Env) : WordOK (reset.run X) [] := by
  have r := reset_run X
  refine ⟨by rw [r]; simp, by rw [r]; simp [decimal], ?_, ?_, by rw [r]; simp [heavy, Pauli.count]⟩
  · simp only [pk, pkF, r, BIN, SYN]; simp [binary]
  · simp only [pk, pkF, r, BIN, SYN]; simp [wsyn, xorUpTo]

theorem rest_reset {X : Env} {done line} : Rest (reset.run X) done line ↔ Rest X done line :=
  Rest.congr fun j hj => by rw [reset_run]; unfold restVar at hj; rw [if_neg (by ow)]

theorem run_writeTab_n (base : Nat) (hb : 48 ≤ base) (X : Env) : ∀ n, n ≤ 5 → ∀ j,
    (each (fun k => setAt (base + k) (mul (const 5) (cap (V 13) 255)) (V (BIN + k))) n).run X j =
      if base + 5 * min (X 13) 255 ≤ j ∧ j < base + 5 * min (X 13) 255 + n then
        X (BIN + (j - (base + 5 * min (X 13) 255))) else X j
  | 0, _, j => by simp [each, Stmt.run]; omega
  | n + 1, hn, j => by
    have ih := run_writeTab_n base hb X n (by omega)
    have step : (each (fun k => setAt (base + k) (mul (const 5) (cap (V 13) 255)) (V (BIN + k))) (n + 1)).run X j =
        let E := (each (fun k => setAt (base + k) (mul (const 5) (cap (V 13) 255)) (V (BIN + k))) n).run X
        (E.set (base + n + 5 * min (E 13) 255) (E (BIN + n))) j := rfl
    rw [step]
    generalize hE : (each (fun k => setAt (base + k) (mul (const 5) (cap (V 13) 255)) (V (BIN + k))) n).run X = E at ih
    have e13 : E 13 = X 13 := by rw [ih, if_neg (by omega)]
    have eb : E (BIN + n) = X (BIN + n) := by rw [ih, if_neg (by ow)]
    simp only [Env.set, e13, eb]
    by_cases hj : j = base + n + 5 * min (X 13) 255
    · rw [if_pos hj, if_pos (by omega)]; congr 1; omega
    · rw [if_neg hj, ih]
      by_cases h1 : base + 5 * min (X 13) 255 ≤ j ∧ j < base + 5 * min (X 13) 255 + n
      · rw [if_pos h1, if_pos (by omega)]
      · rw [if_neg h1, if_neg (by omega)]

/-- The tables written for qubit line `e 13`, from `base`. -/
theorem run_writeTab (base : Nat) (hb : 48 ≤ base) (X : Env) (j : Nat) :
    (writeTab base).run X j = if base + 5 * min (X 13) 255 ≤ j ∧ j < base + 5 * min (X 13) 255 + 5 then
      X (BIN + (j - (base + 5 * min (X 13) 255))) else X j :=
  run_writeTab_n base hb X 5 (by omega) j

/-- A table after qubit line `c` is written. -/
theorem pk_writeTab (base : Nat) (hb : 48 ≤ base) (X : Env) (i : Nat) :
    pk ((writeTab base).run X) (base + 5 * i) =
      if i = min (X 13) 255 then pk X BIN else pk X (base + 5 * i) := by
  simp only [pk, pkF, run_writeTab base hb]
  by_cases h : i = min (X 13) 255
  · subst h; simp
  · rw [if_neg h]
    rw [if_neg (by omega), if_neg (by omega), if_neg (by omega), if_neg (by omega), if_neg (by omega)]

theorem writeTab_low (base : Nat) (hb : 48 ≤ base) (X : Env) (j : Nat) (h : j < base) : (writeTab base).run X j = X j := by
  rw [run_writeTab base hb, if_neg (by omega)]

theorem tabs_writeX (X : Env) (c13 : X 13 < 256) :
    tabX ((writeTab XT).run X) = (fun i => if i = X 13 then pk X BIN else tabX X i) ∧
    tabZ ((writeTab XT).run X) = tabZ X := by
  constructor <;> funext i
  · simp only [tabX]
    have := pk_writeTab XT (by decide) X i
    rw [Nat.min_eq_left (show X 13 ≤ 255 by omega)] at this
    by_cases hi : i = X 13
    · subst hi; simp [this, c13]
    · rw [if_neg hi]; split <;> simp_all
  · simp only [tabZ, pk, pkF, run_writeTab XT (by decide)]
    split
    · rw [if_neg (by ow), if_neg (by ow), if_neg (by ow), if_neg (by ow), if_neg (by ow)]
    · rfl

theorem tabs_writeZ (X : Env) (c13 : X 13 < 256) :
    tabZ ((writeTab ZT).run X) = (fun i => if i = X 13 then pk X BIN else tabZ X i) ∧
    tabX ((writeTab ZT).run X) = tabX X := by
  constructor <;> funext i
  · simp only [tabZ]
    have := pk_writeTab ZT (by decide) X i
    rw [Nat.min_eq_left (show X 13 ≤ 255 by omega)] at this
    by_cases hi : i = X 13
    · subst hi; simp [this, c13]
    · rw [if_neg hi]; split <;> simp_all
  · simp only [tabX, pk, pkF, run_writeTab ZT (by decide)]
    split
    · rw [if_neg (by ow), if_neg (by ow), if_neg (by ow), if_neg (by ow), if_neg (by ow)]
    · rfl

/-- `Rest` of an environment that agrees with `X` below the tables. -/
theorem rest_swap {E X : Env} {done line} (low : ∀ j, j < 48 → E j = X j) :
    Rest E done line ↔ RestT X (tabX E) (tabZ E) done line :=
  RestT.congr fun j hj => low j (by omega)

theorem pk_copy (d s : Nat) (h : s + 5 ≤ d ∨ d + 5 ≤ s) (X : Env) : pk ((copy d s).run X) d = pk X s := by
  simp only [pk, pkF, run_copy d s h]; simp

theorem pk_copy_out (d s base : Nat) (h : s + 5 ≤ d ∨ d + 5 ≤ s) (o : base + 5 ≤ d ∨ d + 5 ≤ base) (X : Env) :
    pk ((copy d s).run X) base = pk X base := by
  simp only [pk, pkF, run_copy d s h]
  rw [if_neg (by omega), if_neg (by omega), if_neg (by omega), if_neg (by omega), if_neg (by omega)]

theorem copy_low (d s : Nat) (h : s + 5 ≤ d ∨ d + 5 ≤ s) (X : Env) (j : Nat) (o : j < d ∨ d + 5 ≤ j) :
    (copy d s).run X j = X j := by
  rw [run_copy d s h, if_neg (by omega)]

theorem tabs_copy (d s : Nat) (h : s + 5 ≤ d ∨ d + 5 ≤ s) (hd : d + 5 ≤ 48) (X : Env) :
    tabX ((copy d s).run X) = tabX X ∧ tabZ ((copy d s).run X) = tabZ X :=
  tab_same fun j hj => copy_low d s h X j (by omega)

theorem cell_snoc {done : List (List Word)} {k j : Nat} {l : List Word} (h : k < done.length) :
    cell (done ++ [l]) k j = cell done k j := by
  simp [cell, List.getD_eq_getElem?_getD, List.getElem?_append_left h]

theorem cell_last {done : List (List Word)} {j : Nat} {l : List Word} : cell (done ++ [l]) done.length j = l.getD j [] := by
  simp [cell, List.getD_eq_getElem?_getD]

theorem line_snoc_lt {line : List Word} {w : Word} {i : Nat} (h : i < line.length) :
    (line ++ [w]).getD i [] = line.getD i [] := by
  simp [List.getD_eq_getElem?_getD, List.getElem?_append_left h]

theorem line_snoc_end {line : List Word} {w : Word} : (line ++ [w]).getD line.length [] = w := by
  simp [List.getD_eq_getElem?_getD]

@[simp] theorem lit_ne_add {a b x : Nat} (h : a < b) : (a = b + x) ↔ False := ⟨fun q => by omega, False.elim⟩
@[simp] theorem add_ne_lit {a b x : Nat} (h : a < b) : (b + x = a) ↔ False := ⟨fun q => by omega, False.elim⟩

theorem len_of_min {l x : Nat} (h : min l long = x) (small : x ≤ 256) : l = x := by simp only [long] at h; omega

theorem cap_succ {l x : Nat} (h : x = min l big) : min (x + 1) big = min (l + 1) big := by
  rw [h]; generalize big = B; omega

theorem pass_at {e : Env} (pass : ∀ k ∈ checkList, ∃ c ∈ k, c.eval e = 0) (i : Nat) (h : i < checkList.length) :
    ∃ c ∈ checkList[i], c.eval e = 0 := pass _ (List.getElem_mem h)

theorem space_ok {word : Word} {done line} (hb : e 0 = 32) (w : WordOK e word) (r : Rest e done line)
    (pass : ∀ k ∈ checkList, ∃ c ∈ k, c.eval e = 0) :
    WordOK (onByteStmt.run e) [] ∧ Rest (onByteStmt.run e) done (line ++ [word]) := by
  have run : onByteStmt.run e = reset.run ((wordEnd.run e).set 8 (min (wordEnd.run e 8 + 1) long)) := by
    rw [onByteStmt, run_no (by simp [isNL, hb]), run_yes (by simp [isSP, hb])]
    rfl
  rw [run]
  clear run
  refine ⟨wordOK_reset _, rest_reset.2 ?_⟩
  obtain ⟨w1, w2, w3, w4, w5⟩ := w
  obtain ⟨r8, r9, r0len, r1len, rstart, rearly, rhead0, rhead, rcols, rcol, rbody, rlisted, rsaved⟩ := r
  have c1 := pass_at pass 0 (by decide)
  have c2 := pass_at pass 1 (by decide)
  have c3 := pass_at pass 2 (by decide)
  have c9 := pass_at pass 8 (by decide)
  simp only [checkList, List.getElem_cons_succ, List.getElem_cons_zero] at c1 c2 c3 c9
  simp [isSP, endw, isNL, hb, Expr.eval] at c1 c2 c3 c9
  have p3 : e 9 = 0 ∨ e 9 = 1 ∨ e 9 = 2 := by clear rlisted rcols rsaved rcol rhead rhead0 rstart rbody; omega
  have len : line.length = e 8 := by
    clear rlisted rcols rsaved rcol rhead rhead0 rstart rbody
    simp only [long] at r8
    rcases p3 with h | h | h
    · have := r0len h; omega
    · have := r1len (by omega); omega
    · have := r1len (by omega); omega
  rcases p3 with h9 | h9 | h9
  · have w01 : e 8 = 0 ∨ e 8 = 1 := by omega
    rcases w01 with h8 | h8
    · have we : wordEnd.run e = e.set 10 (e 2) := by
        rw [wordEnd, run_yes (by simp [h9, Expr.eval]), run_yes (by simp [h8, Expr.eval])]; rfl
      have nil : line = [] := List.eq_nil_of_length_eq_zero (by omega)
      subst nil
      rw [we]; clear we
      unfold Rest
      simp only [tabX_low (show 8 < 48 by omega), tabZ_low (show 8 < 48 by omega), tabX_low (show 10 < 48 by omega),
        tabZ_low (show 10 < 48 by omega)]
      unfold RestT
      simp [Env.set, h9, h8, rstart, w2, long]
      exact ⟨(rstart h9).2.2, rearly (by omega)⟩
    · have we : wordEnd.run e = e.set 11 (e 2) := by
        rw [wordEnd, run_yes (by simp [h9, Expr.eval]), run_no (by simp [h8, Expr.eval]), run_yes (by simp [h8, Expr.eval])]; rfl
      rw [we]; clear we
      unfold Rest
      simp only [tabX_low (show 8 < 48 by omega), tabZ_low (show 8 < 48 by omega), tabX_low (show 11 < 48 by omega),
        tabZ_low (show 11 < 48 by omega)]
      have one : line.length = 1 := by omega
      have h0 := (rhead0 h9).1 (by omega)
      unfold RestT
      simp [Env.set, h9, h8, rstart h9, w2, line_snoc_lt (show 0 < line.length by omega), h0, one, long]
      exact ⟨(rstart h9).2.2, rearly (by omega)⟩
  · have h8 : e 8 = 0 := by omega
    have hd := rhead (by omega)
    have hc := rcols (by omega)
    have hl := rcol h9
    have c13 : e 13 < 256 := by have a1 := hl.2.1; have a2 := hd.2.2.2.2.1; clear rlisted; omega
    have we : wordEnd.run e = (writeTab XT).run e := by
      rw [wordEnd, run_no (by simp [h9, Expr.eval]), run_yes (by simp [h9, Expr.eval]), run_yes (by simp [h8, Expr.eval])]
    have nil : line = [] := List.eq_nil_of_length_eq_zero (by omega)
    subst nil
    rw [we]; clear we
    have k : e 1 = e 11 := c9.elim (fun h => absurd h9 h) id
    have mlen : word.length = e 11 := len_of_min (w1.symm.trans k) hd.2.2.2.2.2.1
    have bin : pk e BIN = binary word := by rw [w3, binary_mod (by rw [mlen]; have := hd.2.2.2.2.2.1; omega)]
    have ⟨tx, tz⟩ := tabs_writeX e c13
    have low : ∀ j, j < 48 → ((writeTab XT).run e).set 8 (min ((writeTab XT).run e 8 + 1) long) j =
        (e.set 8 (min (e 8 + 1) long)) j := fun j hj => by
      simp only [Env.set, writeTab_low XT (by decide) e _ (show 8 < XT by decide)]
      split
      · rfl
      · exact writeTab_low XT (by decide) e j (by ow)
    rw [rest_swap low, tabX_low (show 8 < 48 by omega), tabZ_low (show 8 < 48 by omega), tx, tz]
    unfold RestT
    have r20 : ∀ w, w ≤ 7 → (e.set 8 (min (e 8 + 1) long)) (20 + w) = e (20 + w) := fun w hw => by simp [Env.set]
    simp [Env.set, h9, h8, hc.1, mlen, bin, hl.1, hl.2.1, r20, long]
    refine ⟨rearly (by omega), hd, fun i hi => ?_, fun w hw => ?_⟩
    · rw [if_neg (by omega)]; exact hc.2.1 i hi
    · exact hc.2.2 w hw
  · have h8 : e 8 = 0 := by omega
    have we : wordEnd.run e = (((copy SAV SYN).run e).set 15 (e 5)).set 16 (e 1) := by
      rw [wordEnd, run_no (by simp [h9, Expr.eval]), run_no (by simp [h9, Expr.eval]), when, run_yes (by simp [h9, Expr.eval]),
        when, run_yes (by simp [h8, Expr.eval])]
      simp only [Stmt.run, Expr.eval, V]
      rw [copy_low SAV SYN (by decide) e 5 (by decide), Env.set, if_neg (by decide),
        copy_low SAV SYN (by decide) e 1 (by decide)]
    have nil : line = [] := List.eq_nil_of_length_eq_zero (by omega)
    subst nil
    rw [we]; clear we
    have ⟨tx, tz⟩ := tabs_copy SAV SYN (by decide) (by decide) e
    unfold Rest
    simp only [tabX_low (show 8 < 48 by omega), tabZ_low (show 8 < 48 by omega), tabX_low (show 15 < 48 by omega),
      tabZ_low (show 15 < 48 by omega), tabX_low (show 16 < 48 by omega), tabZ_low (show 16 < 48 by omega), tx, tz]
    have cl : ∀ j, (j < 38 ∨ 43 ≤ j) → (copy SAV SYN).run e j = e j := fun j hj => copy_low SAV SYN (by decide) e j hj
    have ps : pk ((copy SAV SYN).run e) SAV = pk e SYN := pk_copy SAV SYN (by decide) e
    have pp : pk ((copy SAV SYN).run e) PRV = pk e PRV := pk_copy_out SAV SYN PRV (by decide) (by decide) e
    have hd := rhead (by omega)
    have hc := rcols (by omega)
    have hb2 := rbody (by omega)
    unfold RestT
    simp [Env.set, h9, h8, ← w4, w5, w1, hb2, cl, ps, pp, long]
    refine ⟨hd, ⟨fun i hi => hc.2.1 i (by omega), fun w hw => ?_⟩, ?_⟩
    · rw [cl _ (by omega), ← hb2.1]; exact hc.2.2 w hw
    · obtain ⟨n, hn, L, hL⟩ := rlisted (by omega)
      subst hn
      exact ⟨L, hL⟩

theorem run_grow (env : Env) : ∀ (l : List Nat), (∀ w ∈ l, 1 ≤ w ∧ w ≤ 7) → l.Pairwise (· > ·) →
    ∀ w, (grow l).run env (20 + w) = if w ∈ l then min (env (20 + w) + 3 * env (19 + w)) big else env (20 + w)
  | [], _, _, w => by simp [grow, Stmt.run]
  | v :: l, small, sorted, w => by
    simp only [List.pairwise_cons] at sorted
    have step : (grow (v :: l)).run env = (grow l).run (env.set (20 + v)
        (min (env (20 + v) + 3 * env (19 + v)) big)) := by
      simp [grow, Stmt.run, Expr.eval, Nat.mul_comm]
    rw [step, run_grow _ l (fun w hw => small w (by simp [hw])) sorted.2 w]
    have hv := small v (by simp)
    by_cases hw : w = v
    · have : v ∉ l := fun m => Nat.lt_irrefl _ (sorted.1 v m)
      simp [hw, this, Env.set]
    · have h20 : 20 + w ≠ 20 + v := by omega
      by_cases m : w ∈ l
      · have : v > w := sorted.1 w m
        have h19 : 19 + w ≠ 20 + v := by omega
        simp [m, hw, Env.set, h20, h19]
      · simp [m, hw, Env.set, h20]

/-! ## The end of a line -/

theorem small_big : 257 ≤ big := by unfold big; decide

theorem min_small {x y : Nat} (h : min x big = y) (s : y ≤ 256) : x = y := by
  have := small_big; omega

theorem grow_keep (env : Env) (j : Nat) (h : j < 21 ∨ 28 ≤ j) : (grow [7, 6, 5, 4, 3, 2, 1]).run env j = env j := by
  rcases h with h | h
  · exact Stmt.run_keeps (by revert h; revert j; decide)
  · exact Stmt.run_under (lo := 28) (by decide) j h

theorem grow_at (env : Env) (w : Nat) (hw : w ≤ 7) : (grow [7, 6, 5, 4, 3, 2, 1]).run env (20 + w) =
    if w = 0 then env 20 else min (env (20 + w) + 3 * env (19 + w)) big := by
  rw [run_grow env _ (by decide) (by decide) w]
  have : w ∈ [7, 6, 5, 4, 3, 2, 1] ↔ w ≠ 0 := by
    constructor
    · intro m; simp at m; omega
    · intro m; simp; omega
  by_cases h : w = 0
  · subst h; simp
  · simp [this, h]

theorem total_zero : ∀ k, total k 0 = 1
  | 0 => rfl
  | _ + 1 => rfl

theorem total_step (k w : Nat) (hw : 1 ≤ w) :
    min (min (total k w) big + 3 * min (total k (w - 1)) big) big = min (total (k + 1) w) big := by
  obtain ⟨v, rfl⟩ : ∃ v, w = v + 1 := ⟨w - 1, by omega⟩
  have := total_mono k v
  simp only [total, Nat.add_sub_cancel]
  omega

theorem newline_ok {word : Word} {done line} (hb : e 0 = 10) (bd : ∀ i, 28 ≤ i → i < 2608 → e i < 2 ^ 62)
    (w : WordOK e word) (r : Rest e done line) (pass : ∀ k ∈ checkList, ∃ c ∈ k, c.eval e = 0) :
    WordOK (onByteStmt.run e) [] ∧ Rest (onByteStmt.run e) (done ++ [line ++ [word]]) [] := by
  have run : onByteStmt.run e = reset.run ((lineEnd.run (wordEnd.run e)).set 8 0) := by
    rw [onByteStmt, run_yes (by simp [isNL, hb])]
    rfl
  rw [run]
  clear run
  refine ⟨wordOK_reset _, rest_reset.2 ?_⟩
  obtain ⟨w1, w2, w3, w4, w5⟩ := w
  obtain ⟨r8, r9, r0len, r1len, rstart, rearly, rhead0, rhead, rcols, rcol, rbody, rlisted, rsaved⟩ := r
  have c0 := pass_at pass 0 (by decide)
  have c3 := pass_at pass 3 (by decide)
  have c4 := pass_at pass 4 (by decide)
  have c5 := pass_at pass 5 (by decide)
  have c6 := pass_at pass 6 (by decide)
  have c7 := pass_at pass 7 (by decide)
  have c8 := pass_at pass 8 (by decide)
  have c9 := pass_at pass 9 (by decide)
  have c10 := pass_at pass 10 (by decide)
  have c12 := pass_at pass 12 (by decide)
  simp only [checkList, List.getElem_cons_succ, List.getElem_cons_zero] at c0 c3 c4 c5 c6 c7 c8 c9 c10 c12
  simp [isSP, endw, isNL, hb, Expr.eval] at c0 c3 c4 c5 c6 c7 c8 c9 c10 c12
  have p3 : e 9 = 0 ∨ e 9 = 1 ∨ e 9 = 2 := by clear rlisted; omega
  have len : line.length = e 8 := by
    clear rlisted rcols rsaved rcol rhead rhead0 rstart rbody c3 c4 c5 c6 c7 c8 c9 c10 c12 pass
    simp only [long] at r8
    rcases p3 with h | h | h
    · have := r0len h; omega
    · have := r1len (by omega); omega
    · have := r1len (by omega); omega
  rcases p3 with h9 | h9 | h9
  · have h8 : e 8 = 2 := c3.resolve_left (fun h => h h9)
    have two : line.length = 2 := len.trans h8
    have b10 : e 10 ≤ 256 := c4.resolve_left (fun h => h h9)
    have b11 : e 11 ≤ 256 := c5.resolve_left (fun h => h h9)
    have b12 : e 2 ≤ 7 := c6.resolve_left (fun h => h h9)
    clear c3 c4 c5 c6 c7 c8 c9 c10 c12 pass
    have we : wordEnd.run e = e.set 12 (e 2) := by
      rw [wordEnd, run_yes (by simp [h9, Expr.eval]), run_no (by simp [h8, Expr.eval]), run_no (by simp [h8, Expr.eval])]
      rfl
    rw [we]; clear we
    have ⟨d0, ns, fs⟩ := rstart h9
    subst d0
    have hd := rhead0 h9
    have n10 : e 10 = decimal (line.getD 0 []) := (min_small (hd.1 (by rw [two]; decide)).symm b10).symm
    have n11 : e 11 = decimal (line.getD 1 []) := (min_small (hd.2 (by rw [two]; decide)).symm b11).symm
    have n12 : e 2 = decimal word := (min_small w2.symm (Nat.le_trans b12 (by decide))).symm
    have le : lineEnd.run (e.set 12 (e 2)) = (e.set 12 (e 2)).set 9 (if e 10 = 0 then 2 else 1) := by
      rw [lineEnd, run_yes (by simp [Env.set, h9, Expr.eval])]
      by_cases hn : e 10 = 0
      · rw [run_no (by simp [Env.set, hn, Expr.eval])]; simp [hn, Stmt.run, Expr.eval]
      · rw [run_yes (by simp [Env.set, hn, Expr.eval])]; simp [hn, Stmt.run, Expr.eval]
    rw [le]; clear le
    unfold Rest
    simp only [tabX_low (show 8 < 48 by omega), tabZ_low (show 8 < 48 by omega), tabX_low (show 9 < 48 by omega),
      tabZ_low (show 9 < 48 by omega), tabX_low (show 12 < 48 by omega), tabZ_low (show 12 < 48 by omega)]
    unfold RestT
    have c00 : cell [line ++ [word]] 0 0 = line.getD 0 [] := line_snoc_lt (by omega)
    have c01 : cell [line ++ [word]] 0 1 = line.getD 1 [] := line_snoc_lt (by omega)
    have c02 : cell [line ++ [word]] 0 2 = word := by
      have := line_snoc_end (line := line) (w := word); rw [two] at this; exact this
    simp only [List.nil_append] at c00 c01 c02 ⊢
    have t0 : ∀ w, total 0 w = 1 := fun w => rfl
    have one : (1 : Nat) = min 1 big := by have := small_big; omega
    by_cases hn : e 10 = 0
    · simp only [Env.set, hn, ns, c00, c01, c02, ← n10, ← n11, ← n12, h9, t0, fs]
      simp [long]
      have r := rearly (by omega)
      refine ⟨⟨b11, b12⟩, fun w hw => by rw [fs w hw, t0]; exact one, [], by simp, by simp, by simp [r.2], by simp⟩
    · simp only [Env.set, hn, ns, c00, c01, c02, ← n10, ← n11, ← n12, h9, t0, fs]
      simp [long]
      exact ⟨rearly (by omega), ⟨b10, b11, b12⟩, fun w hw => by rw [fs w hw, t0]; exact one, Nat.pos_of_ne_zero hn⟩
  · have h8 : e 8 = 1 := c7.resolve_left (fun h => h h9)
    have k : e 1 = e 11 := c8.resolve_left (fun h => h h9)
    clear c0 c3 c4 c5 c6 c7 c8 c9 c10 c12 pass
    have one : line.length = 1 := len.trans h8
    have hd := rhead (by omega)
    have hc := rcols (by omega)
    have hl := rcol h9
    clear rlisted rsaved rhead0 rstart rbody rcols rcol rhead
    have c13 : e 13 < 256 := by have a1 := hl.2.1; have a2 := hd.2.2.2.2.1; omega
    have mlen : word.length = e 11 := len_of_min (w1.symm.trans k) hd.2.2.2.2.2.1
    have bin : pk e BIN = binary word := by rw [w3, binary_mod (by rw [mlen]; have := hd.2.2.2.2.2.1; omega)]
    have we : wordEnd.run e = (writeTab ZT).run e := by
      rw [wordEnd, run_no (by simp [h9, Expr.eval]), run_yes (by simp [h9, Expr.eval]), run_no (by simp [h8, Expr.eval])]
    rw [we]; clear we
    have ⟨tz1, tx1⟩ := tabs_writeZ e c13
    have w0 : ∀ j, j < 48 → (writeTab ZT).run e j = e j := fun j hj => writeTab_low ZT (by decide) e j (by ow)
    generalize hE2 : (grow [7, 6, 5, 4, 3, 2, 1]).run ((writeTab ZT).run e) = E2
    have g : ∀ j, j < 21 → E2 j = e j := fun j hj => by
      rw [← hE2, grow_keep _ _ (.inl hj), w0 j (by omega)]
    have g48 : ∀ j, 28 ≤ j → E2 j = (writeTab ZT).run e j := fun j hj => by
      rw [← hE2, grow_keep _ _ (.inr hj)]
    have gx : tabX E2 = tabX e := by
      rw [← tx1]; exact tab_same (fun j hj => g48 j (by omega)) |>.1
    have gz : tabZ E2 = fun i => if i = e 13 then pk e BIN else tabZ e i := by
      rw [← tz1]; exact tab_same (fun j hj => g48 j (by omega)) |>.2
    have gp : pk E2 PRV = pk e PRV := by
      simp only [pk, pkF, PRV]; rw [g48 _ (by omega), g48 _ (by omega), g48 _ (by omega), g48 _ (by omega),
        g48 _ (by omega), w0 _ (by omega), w0 _ (by omega), w0 _ (by omega), w0 _ (by omega), w0 _ (by omega)]
    have gF : ∀ w, w ≤ 7 → E2 (20 + w) = min (total (e 13 + 1) w) big := by
      intro w hw
      rw [← hE2, grow_at _ w hw]
      have e20 : ∀ v, v ≤ 7 → ((writeTab ZT).run e) (20 + v) = e (20 + v) := fun v hv => w0 _ (by omega)
      by_cases w0' : w = 0
      · subst w0'; rw [if_pos rfl, e20 0 (by omega), hc.2.2 0 (by omega), total_zero, total_zero]
      · rw [if_neg w0', e20 w hw, show 19 + w = 20 + (w - 1) by omega, e20 (w - 1) (by omega), hc.2.2 w hw,
          hc.2.2 (w - 1) (by omega)]
        exact total_step _ _ (by omega)
    have le : lineEnd.run ((writeTab ZT).run e) =
        if e 13 + 1 = e 10 then (E2.set 13 (e 13 + 1)).set 9 2 else E2.set 13 (e 13 + 1) := by
      rw [lineEnd, run_no (by simp [w0 9 (by omega), h9, Expr.eval]), run_yes (by simp [w0 9 (by omega), h9, Expr.eval])]
      show (Stmt.seq (set 13 (cap (add (V 13) (const 1)) long)) (when (eqE (V 13) (V 10)) (set 9 (const 2)))).run
        ((grow [7, 6, 5, 4, 3, 2, 1]).run ((writeTab ZT).run e)) = _
      rw [hE2]
      have m : min (e 13 + 1) long = e 13 + 1 := by simp only [long]; omega
      simp [Stmt.run, when, Expr.eval, Env.set, g 13 (by omega), g 10 (by omega), m]
    rw [le]; clear le
    have dl := hl.1
    have cold : ∀ i j, i < e 13 → cell (done ++ [line ++ [word]]) (i + 1) j = cell done (i + 1) j :=
      fun i j hi => cell_snoc (by omega)
    have cnew0 : cell (done ++ [line ++ [word]]) (e 13 + 1) 0 = line.getD 0 [] := by
      rw [← dl, cell_last]; exact line_snoc_lt (by omega)
    have cnew1 : cell (done ++ [line ++ [word]]) (e 13 + 1) 1 = word := by
      rw [← dl, cell_last]; have := line_snoc_end (line := line) (w := word); rw [one] at this; exact this
    have c0j : ∀ j, cell (done ++ [line ++ [word]]) 0 j = cell done 0 j := fun j => cell_snoc (by omega)
    have tl := hl.2.2 (by omega)
    obtain ⟨hdne, d10, d11, d12, b10, b11, b12⟩ := hd
    have colFact : ∀ i, i < e 13 + 1 → tabX e i = binary (cell (done ++ [line ++ [word]]) (i + 1) 0) ∧
        (if i = e 13 then pk e BIN else tabZ e i) = binary (cell (done ++ [line ++ [word]]) (i + 1) 1) ∧
        (cell (done ++ [line ++ [word]]) (i + 1) 0).length = decimal (cell done 0 1) ∧
        (cell (done ++ [line ++ [word]]) (i + 1) 1).length = decimal (cell done 0 1) := by
      intro i hi
      rw [← d11]
      by_cases hic : i = e 13
      · subst hic
        rw [if_pos rfl, cnew0, cnew1, bin]
        exact ⟨tl.1, rfl, tl.2, mlen⟩
      · rw [if_neg hic, cold i 0 (by omega), cold i 1 (by omega)]
        exact hc.2.1 i (by omega)
    have lt : e 13 + 1 ≤ decimal (cell done 0 0) := by rw [← d10]; exact hl.2.1
    have r := rearly (by omega)
    by_cases hf : e 13 + 1 = e 10
    · rw [if_pos hf]
      unfold Rest
      simp only [tabX_low (show 8 < 48 by omega), tabZ_low (show 8 < 48 by omega), tabX_low (show 9 < 48 by omega),
        tabZ_low (show 9 < 48 by omega), tabX_low (show 13 < 48 by omega), tabZ_low (show 13 < 48 by omega), gx, gz]
      unfold RestT
      simp [Env.set, g 10 (by omega), g 11 (by omega), g 12 (by omega), g 17 (by omega), g 18 (by omega), gF, c0j, cold,
        cnew0, cnew1, d10, d11, d12, b10, b11, b12]
      refine ⟨⟨d10 ▸ b10, d11 ▸ b11, d12 ▸ b12⟩, ⟨lt, colFact, gF⟩, ⟨d10 ▸ hf, by rw [← d10, ← hf, dl]; exact Nat.le_refl _⟩, [],
        by simp, by simp, by simp [r.2], by simp⟩
    · rw [if_neg hf]
      unfold Rest
      simp only [tabX_low (show 8 < 48 by omega), tabZ_low (show 8 < 48 by omega),
        tabX_low (show 13 < 48 by omega), tabZ_low (show 13 < 48 by omega), gx, gz]
      unfold RestT
      simp [Env.set, g 9 (by omega), g 10 (by omega), g 11 (by omega), g 12 (by omega), g 17 (by omega), g 18 (by omega),
        gF, c0j, cold, cnew0, cnew1, h9, d10, d11, d12, b10, b11, b12]
      refine ⟨r, ⟨d10 ▸ b10, d11 ▸ b11, d12 ▸ b12⟩, ⟨lt, colFact, gF⟩, dl, ?_⟩
      have := hl.2.1; rw [← d10]; omega
  · have hc := rcols (by omega)
    have hd := rhead (by omega)
    have hb2 := rbody (by omega)
    have c0j : ∀ j, cell (done ++ [line ++ [word]]) 0 j = cell done 0 j := fun j => cell_snoc (by omega)
    have cold : ∀ i j, i < e 13 → cell (done ++ [line ++ [word]]) (i + 1) j = cell done (i + 1) j :=
      fun i j hi => cell_snoc (by omega)
    have colFact : ∀ i, i < e 13 → tabX e i = binary (cell (done ++ [line ++ [word]]) (i + 1) 0) ∧
        tabZ e i = binary (cell (done ++ [line ++ [word]]) (i + 1) 1) ∧
        (cell (done ++ [line ++ [word]]) (i + 1) 0).length = e 11 ∧
        (cell (done ++ [line ++ [word]]) (i + 1) 1).length = e 11 := by
      intro i hi; rw [cold i 0 hi, cold i 1 hi]; exact hc.2.1 i hi
    have w01 : e 8 = 0 ∨ e 8 = 1 := by have := r1len (by omega); omega
    rcases w01 with h8 | h8
    · -- the count
      have we : wordEnd.run e = (((copy SAV SYN).run e).set 15 (e 5)).set 16 (e 1) := by
        rw [wordEnd, run_no (by simp [h9, Expr.eval]), run_no (by simp [h9, Expr.eval]), when,
          run_yes (by simp [h9, Expr.eval]), when, run_yes (by simp [h8, Expr.eval])]
        simp only [Stmt.run, Expr.eval, V]
        rw [copy_low SAV SYN (by decide) e 5 (by decide), Env.set, if_neg (by decide),
          copy_low SAV SYN (by decide) e 1 (by decide)]
      rw [we]; clear we
      have cl : ∀ j, (j < 38 ∨ 43 ≤ j) → (copy SAV SYN).run e j = e j := fun j hj => copy_low SAV SYN (by decide) e j hj
      have pp : pk ((copy SAV SYN).run e) PRV = pk e PRV := pk_copy_out SAV SYN PRV (by decide) (by decide) e
      have ⟨tx, tz⟩ := tabs_copy SAV SYN (by decide) (by decide) e
      have le : lineEnd.run ((((copy SAV SYN).run e).set 15 (e 5)).set 16 (e 1)) =
          (((((copy SAV SYN).run e).set 15 (e 5)).set 16 (e 1)).set 19 (e 2)).set 9 3 := by
        rw [lineEnd, run_no (by simp [Env.set, cl, h9, Expr.eval]), run_no (by simp [Env.set, cl, h9, Expr.eval]), when,
          run_yes (by simp [Env.set, cl, h9, Expr.eval]), run_no (by simp [Env.set, cl, h8, Expr.eval])]
        simp [Stmt.run, Expr.eval, Env.set, cl]
      rw [le]; clear le
      unfold Rest
      simp only [tabX_low (show 8 < 48 by omega), tabZ_low (show 8 < 48 by omega), tabX_low (show 9 < 48 by omega),
        tabZ_low (show 9 < 48 by omega), tabX_low (show 19 < 48 by omega), tabZ_low (show 19 < 48 by omega),
        tabX_low (show 15 < 48 by omega), tabZ_low (show 15 < 48 by omega), tabX_low (show 16 < 48 by omega),
        tabZ_low (show 16 < 48 by omega), tx, tz]
      unfold RestT
      simp [Env.set, c0j, colFact, hb2, cl, pp]
      refine ⟨hd.2, ⟨fun i hi => colFact i (by omega), fun w hw => by rw [cl _ (by omega), ← hb2.1]; exact hc.2.2 w hw⟩,
        by omega, ?_⟩
      obtain ⟨n, hn, L, hL⟩ := rlisted (by omega)
      subst hn
      exact ⟨L, hL⟩
    · -- a Pauli
      have s16 : e 16 = e 10 := (c9.resolve_left (fun h => h h9)).resolve_left (fun h => h h8)
      have s15 : e 15 ≤ e 12 := (c10.resolve_left (fun h => h h9)).resolve_left (fun h => h h8)
      have below : e 17 = 0 ∨ pk e PRV < pk e SAV := by
        obtain ⟨c, hc, z⟩ := pass_at pass 11 (by decide)
        simp only [checkList, List.getElem_cons_succ, List.getElem_cons_zero, List.mem_cons, List.mem_nil_iff,
          or_false] at hc
        rcases hc with rfl | rfl | rfl | rfl | rfl
        · simp [isNL, hb] at z
        · simp [h9, Expr.eval] at z
        · simp [h8, Expr.eval] at z
        · exact .inl z
        · refine .inr (below_lt PRV SAV 5 (fun j hj => ⟨bd _ (by ow) (by ow), bd _ (by ow) (by ow)⟩) ?_)
          simp only [eval_notE] at z
          intro zero; rw [zero] at z; simp at z
      have ⟨v14, v15, v16⟩ := rsaved h9 (by omega)
      have we : wordEnd.run e = e := by
        rw [wordEnd, run_no (by simp [h9, Expr.eval]), run_no (by simp [h9, Expr.eval]), when,
          run_yes (by simp [h9, Expr.eval]), when, run_no (by simp [h8, Expr.eval])]; rfl
      rw [we]; clear we
      have cl : ∀ j, (j < 43 ∨ 48 ≤ j) → (copy PRV SAV).run e j = e j := fun j hj => copy_low PRV SAV (by decide) e j hj
      have pp : pk ((copy PRV SAV).run e) PRV = pk e SAV := pk_copy PRV SAV (by decide) e
      have ps : pk ((copy PRV SAV).run e) SAV = pk e SAV := pk_copy_out PRV SAV SAV (by decide) (by decide) e
      have ⟨tx, tz⟩ := tabs_copy PRV SAV (by decide) (by decide) e
      have le : lineEnd.run e = (((copy PRV SAV).run e).set 17 1).set 18 (min (e 18 + 1) big) := by
        rw [lineEnd, run_no (by simp [h9, Expr.eval]), run_no (by simp [h9, Expr.eval]), when,
          run_yes (by simp [h9, Expr.eval]), run_yes (by simp [h8, Expr.eval])]
        simp [Stmt.run, Expr.eval, Env.set, cl]
      rw [le]; clear le
      unfold Rest
      simp only [tabX_low (show 8 < 48 by omega), tabZ_low (show 8 < 48 by omega), tabX_low (show 17 < 48 by omega),
        tabZ_low (show 17 < 48 by omega), tabX_low (show 18 < 48 by omega), tabZ_low (show 18 < 48 by omega), tx, tz]
      have b10 := hd.2.2.2.2.1
      have b12 := hd.2.2.2.2.2.2
      clear c0 c3 c4 c5 c6 c7 c8 c9 c10 c12 pass
      obtain ⟨n, hn, L, sorted, small, count, prev⟩ := rlisted (by omega)
      subst hn
      unfold RestT
      simp [Env.set, c0j, colFact, hb2, h9, cl, pp, ps]
      have plen : (line.getD 0 []).length = e 10 := len_of_min (v16.symm.trans s16) b10
      have key : natSyn (tabX e) (tabZ e) (pauliOf (e 10) (line.getD 0 [])) = pk e SAV := by
        rw [v14, wsyn_natSyn _ _ _ plen b10]
      have lt : ∀ a ∈ L, natSyn (tabX e) (tabZ e) a < pk e SAV := fun a ha => by
        have ⟨one, le⟩ := prev a ha
        rcases below with z | z
        · omega
        · omega
      refine ⟨hd.2, ⟨fun i hi => colFact i (by omega), fun w hw => by rw [cl _ (by omega), ← hb2.1]; exact hc.2.2 w hw⟩,
        by omega, L ++ [pauliOf (e 10) (line.getD 0 [])], ?_, ?_, ?_, ?_⟩
      · rw [List.pairwise_append]
        refine ⟨sorted, List.pairwise_singleton _ _, fun a ha b hb => ?_⟩
        simp only [List.mem_singleton] at hb
        subst hb
        rw [key]; exact lt a ha
      · intro p hp
        simp only [List.mem_append, List.mem_singleton] at hp
        rcases hp with hp | rfl
        · exact small p hp
        · rw [weight_pauliOf _ plen]
          have := v15; simp only [long] at this; omega
      · rw [List.length_append, List.length_singleton]; exact cap_succ count
      · intro p hp
        simp only [List.mem_append, List.mem_singleton] at hp
        rcases hp with hp | rfl
        · have := lt p hp; omega
        · have := Nat.le_of_eq key; simpa [List.getD_eq_getElem?_getD] using this

/-! ## Every byte -/

theorem onByteStmt_keeps : onByteStmt.keeps 7 = true := by decide +kernel

theorem step_inv {env : Env} {s : Split} (h : Inv env s) (b : Byte) : Inv (checker.onByte env b) (s.read b) := by
  have ch := Machine.checked checker_ok
  have wb := ch.withByte h.1 b
  refine ⟨Stmt.within ch.step wb, ?_⟩
  replace h := h.2
  have run : checker.onByte env b = onByteStmt.run ((allChecks checkList).run (env.set 0 b.toNat)) := rfl
  rw [run]
  have ⟨a, _, c⟩ := allChecks_run checkList (env.set 0 b.toNat)
  have e0 : ∀ j, 1 ≤ j → (env.set 0 b.toNat) j = env j := fun j hj => by simp [Env.set]; omega
  have k7 := Stmt.run_keeps (env := (allChecks checkList).run (env.set 0 b.toNat)) onByteStmt_keeps
  refine ⟨?_, fun one => ?_⟩
  · rw [k7]; rcases a with a | a <;> rw [a]
    · rw [e0 7 (by omega)]; exact h.1
    · omega
  · rw [k7] at one
    have ⟨o7, same, pass⟩ := c one
    have bd := words_small wb
    rw [same]
    rw [same] at k7
    have ⟨w, r⟩ := h.2 (by rw [← e0 7 (by omega)]; exact o7)
    have w' := (WordOK.congr e0).2 w
    have r' := (Rest.congr fun j hj => e0 j (by unfold restVar at hj; omega)).2 r
    have hb : (env.set 0 b.toNat) 0 = b.toNat := by simp [Env.set]
    have small : b.toNat < 256 := b.isLt
    by_cases nl : b.toNat = 10
    · have : s.read b = ⟨s.done ++ [s.line ++ [s.word]], [], []⟩ := by
        simp [Split.read, (bv_eq (show 10 < 256 by omega)).2 nl]
      rw [this]
      exact newline_ok (hb.trans nl) bd w' r' pass
    · by_cases sp : b.toNat = 32
      · have : s.read b = ⟨s.done, s.line ++ [s.word], []⟩ := by
          have : ¬ b = 10#8 := fun q => nl ((bv_eq (show 10 < 256 by omega)).1 q)
          simp [Split.read, this, (bv_eq (show 32 < 256 by omega)).2 sp]
        rw [this]
        exact space_ok (hb.trans sp) w' r' pass
      · have : s.read b = ⟨s.done, s.line, s.word ++ [b]⟩ := by
          have h10 : ¬ b = 10#8 := fun q => nl ((bv_eq (show 10 < 256 by omega)).1 q)
          have h32 : ¬ b = 32#8 := fun q => sp ((bv_eq (show 32 < 256 by omega)).1 q)
          simp [Split.read, h10, h32]
        rw [this]
        exact letter_ok hb nl sp bd w' r'

theorem inv_fold : ∀ (input : List Byte) (env : Env) (s : Split), Inv env s →
    Inv (input.foldl checker.onByte env) (input.foldl Split.read s)
  | [], _, _, h => h
  | b :: rest, env, s, h => inv_fold rest _ _ (step_inv h b)

theorem inv_start : Inv checker.start Split.start := by
  have st : ∀ i, checker.start i = (checkerVars.getD i (0, 0)).1 := fun _ => rfl
  have tail : ∀ i, 28 ≤ i → checker.start i = 0 := fun i hi => by
    rw [st, checkerVars, List.getD_eq_getElem?_getD, List.getElem?_append_right (by simp [headVars]; omega)]
    simp only [headVars, List.length_append, List.length_replicate, List.length_cons, List.length_nil, List.getElem?_replicate]
    split <;> rfl
  refine ⟨(Machine.checked checker_ok).start, by rw [st]; decide, fun _ => ⟨?_, ?_⟩⟩
  · refine ⟨?_, ?_, ?_, ?_, ?_⟩
    · rw [st]; simp [Split.start]; decide
    · rw [st]; simp [Split.start, decimal]; decide
    · simp (disch := omega) only [pk, pkF, BIN, tail]; simp [Split.start, binary]
    · simp (disch := omega) only [pk, pkF, SYN, tail]; simp [Split.start, wsyn, xorUpTo]
    · rw [st]; simp [Split.start, heavy, Pauli.count]; decide
  · have F : ∀ w, w ≤ 7 → checker.start (20 + w) = 1 := by
      intro w hw; rw [st]
      rcases (show w = 0 ∨ w = 1 ∨ w = 2 ∨ w = 3 ∨ w = 4 ∨ w = 5 ∨ w = 6 ∨ w = 7 by omega) with
        h | h | h | h | h | h | h | h <;> subst h <;> decide
    have v8 : checker.start 8 = 0 := by rw [st]; decide
    have v9 : checker.start 9 = 0 := by rw [st]; decide
    have v13 : checker.start 13 = 0 := by rw [st]; decide
    have v17 : checker.start 17 = 0 := by rw [st]; decide
    have v18 : checker.start 18 = 0 := by rw [st]; decide
    unfold Rest RestT
    simp only [Split.start]
    simp [v8, v9, v13, v17, v18, F]
    exact F

/-! ## The verdict -/

theorem eq_of_caps {a b x B : Nat} (h1 : x = min a B) (h2 : x = min b B) (h3 : x ≤ B - 1) (h4 : 1 ≤ B) : a = b := by
  omega

theorem lines_eq (input : List Byte) : lines input =
    (input.foldl Split.read Split.start).done ++ [(input.foldl Split.read Split.start).line ++ [(input.foldl Split.read Split.start).word]] := rfl

/-- **The theorem.** If the checker says 1, then for the rows the input gives, every Pauli of weight at most
`halfOf input` has its own syndrome. -/
theorem verdict_pass (input : List Byte) (one : checker.run input = 1) : DistinctUpTo (rowsOf input) (halfOf input) := by
  have inv := inv_fold input _ _ inv_start
  generalize hs : input.foldl Split.read Split.start = s at inv
  generalize he : input.foldl checker.onByte checker.start = env at inv
  have run : checker.run input = ((checker.plus.eval env : Nat) : Int) - checker.minus.eval env := by
    rw [← he]; rfl
  rw [run] at one
  have m0 : checker.minus.eval env = 0 := rfl
  have plus : checker.plus.eval env = 1 := by rw [m0] at one; omega
  simp only [checker, Expr.eval, eval_eqE, eval_V, eval_leE] at plus
  have b1 : (env 7 == 1) = true := by cases h : (env 7 == 1) <;> simp_all
  have b2 : (env 9 == 3) = true := by cases h : (env 9 == 3) <;> simp_all
  have b4 : (env 18 == env (20 + min (env 12) 7)) = true := by
    cases h : (env 18 == env (20 + min (env 12) 7)) <;> simp_all
  have b5 : Nat.ble (env 18) (big - 1) = true := by cases h : Nat.ble (env 18) (big - 1) <;> simp_all
  simp only [beq_iff_eq, ble_true] at b1 b2 b4 b5
  have ⟨_, r⟩ := inv.2.2 b1
  obtain ⟨_, _, _, _, _, _, _, rhead, rcols, _, rbody, rlisted, _⟩ := r
  have hd := rhead (by omega)
  have hc := rcols (by omega)
  have hb := rbody (by omega)
  obtain ⟨n, hn, L, sorted, small, count, _⟩ := rlisted (by omega)
  have word_eq : ∀ k j, k < s.done.length → wordOf input k j = cell s.done k j := by
    intro k j hk
    simp only [wordOf, lines_eq, hs, cell, List.getD_eq_getElem?_getD, List.getElem?_append_left hk]
  have nq : n = qubits input := by rw [← hn, hd.2.1, qubits, word_eq 0 0 (by omega)]
  have tq : env 12 = halfOf input := by rw [hd.2.2.2.1, halfOf, word_eq 0 2 (by omega)]
  have mq : env 11 = rowCount input := by rw [hd.2.2.1, rowCount, word_eq 0 1 (by omega)]
  subst nq
  apply distinct_of_listed (rowsOf input) (natSyn (tabX env) (tabZ env)) L sorted
  · intro p hp; rw [← tq]; exact small p hp
  · have t7 := hd.2.2.2.2.2.2
    rw [Nat.min_eq_left t7, hc.2.2 (env 12) t7, hb.1, hn, tq] at b4
    exact eq_of_caps count b4 b5 (Nat.le_trans (by decide) small_big)
  · intro p q same
    have cols : ∀ i, i < qubits input → tabX env i = binary (wordOf input (i + 1) 0) ∧
        tabZ env i = binary (wordOf input (i + 1) 1) ∧ (wordOf input (i + 1) 0).length = rowCount input ∧
        (wordOf input (i + 1) 1).length = rowCount input := by
      intro i hi
      have hi' : i < env 13 := by rw [hb.1, hn]; exact hi
      rw [word_eq _ _ (by omega), word_eq _ _ (by omega), ← mq]
      exact hc.2.1 i hi'
    rw [natSyn_congr _ _ (fun i => binary (wordOf input (i + 1) 0)) (fun i => binary (wordOf input (i + 1) 1))
      (fun i hi => ⟨(cols i hi).1, (cols i hi).2.1⟩) p,
      natSyn_congr _ _ (fun i => binary (wordOf input (i + 1) 0)) (fun i => binary (wordOf input (i + 1) 1))
      (fun i hi => ⟨(cols i hi).1, (cols i hi).2.1⟩) q]
    exact natSyn_sound (fun i => wordOf input (i + 1) 0) (fun i => wordOf input (i + 1) 1)
      (fun i hi => ⟨(cols i hi).2.2.1, (cols i hi).2.2.2⟩) p q same

/-- The distance: a 1 means no Pauli other than the identity, of weight at most `2 * halfOf input`, commutes with
every row, so the code has distance at least `2 * halfOf input + 1`. -/
theorem distance_pass (input : List Byte) (one : checker.run input = 1) :
    NoQuietPauli (rowsOf input) (2 * halfOf input) :=
  quiet_of_distinct _ _ (verdict_pass input one)

end X86.Count
