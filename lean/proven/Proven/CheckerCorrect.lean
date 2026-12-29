-- SPDX-License-Identifier: Apache-2.0
module

public import Proven.Checker

/-! The proof that a 1 from the checker means what `Proven/Code.lean` says. -/

@[expose] public section
namespace X86.Count
open Proven.Distance Proven.Distance.Pauli Expr Stmt

variable {env e : Env} {b : Letter}

set_option hygiene false in
/-- `omega` without the hypotheses it trips on. -/
macro "om" : tactic => `(tactic| ((try clear rlisted) <;> (try clear pass) <;> (try clear w2) <;> (try clear w3) <;>
  (try clear rcols) <;> (try clear rhead0) <;> (try clear rsaved) <;> omega))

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

theorem binary_le {w : Word} (h : w.length ≤ 62) : binary w ≤ top := by
  have := binary_lt w
  have : 2 ^ w.length ≤ 2 ^ 62 := Nat.pow_le_pow_right (by omega) h
  simp only [top]; omega

/-! ## A Pauli read from a word -/

theorem foldl_fin (g : Nat → Nat) : ∀ n, (List.finRange n).foldl (fun a (i : Fin n) => a ^^^ g i.val) 0 = xorUpTo n g
  | 0 => rfl
  | n + 1 => by
    rw [List.finRange_succ_last, List.foldl_append, List.foldl_map, xorUpTo_succ]
    simp only [Fin.val_castSucc, Fin.val_last, List.foldl_cons, List.foldl_nil]
    rw [foldl_fin g n]

theorem wsyn_natSyn (vx vz : Nat → Nat) {n : Nat} (w : Word) (len : w.length = n) (small : n ≤ 63) :
    wsyn vx vz w = natSyn vx vz (pauliOf n w) := by
  have := foldl_fin (fun i => (if xishB (w.getD i 0#8) then vx i else 0) ^^^ (if zishB (w.getD i 0#8) then vz i else 0)) n
  unfold wsyn
  rw [show natSyn vx vz (pauliOf n w) = (List.finRange n).foldl (fun a (i : Fin n) =>
    a ^^^ ((if xishB (w.getD i.val 0#8) then vx i.val else 0) ^^^ (if zishB (w.getD i.val 0#8) then vz i.val else 0))) 0
    from rfl, this, len]
  apply xorUpTo_congr
  intro i hi
  simp only [part, Nat.min_eq_left (show i ≤ 63 by omega)]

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

/-! ## Statements -/

/-- No variable from `lo` on is written. -/
def Stmt.under (lo : Nat) : Stmt → Bool
  | .skip => true
  | .set j _ => j < lo
  | .seq a b => a.under lo && b.under lo
  | .ite _ a b => a.under lo && b.under lo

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

theorem run_writeTab (base : Nat) (big3 : 14 ≤ base) :
    ∀ (l : List Nat) (env : Env), l.Nodup → (writeTab base l).run env =
      if env 13 ∈ l then env.set (base + env 13) (env 3) else env
  | [], env, _ => by simp [writeTab, Stmt.run]
  | j :: l, env, nd => by
    rw [List.nodup_cons] at nd
    have step : (writeTab base (j :: l)).run env =
        (writeTab base l).run ((when (eqE (V 13) (const j)) (set (base + j) (V 3))).run env) := rfl
    rw [step]
    by_cases h : env 13 = j
    · subst h
      have : (when (eqE (V 13) (const (env 13))) (set (base + env 13) (V 3))).run env =
          env.set (base + env 13) (env 3) := by simp [when, Stmt.run, Expr.eval]
      rw [this, run_writeTab base big3 l _ nd.2]
      have k : (env.set (base + env 13) (env 3)) 13 = env 13 := by simp [Env.set]; omega
      simp [k, nd.1]
    · have : (when (eqE (V 13) (const j)) (set (base + j) (V 3))).run env = env := by
        simp [when, Stmt.run, Expr.eval, h]
      rw [this, run_writeTab base big3 l _ nd.2]
      simp [h]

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

/-! ## One letter -/

theorem letter_ok {word : Word} {done line} (hb : e 0 = b.toNat) (nl : b.toNat ≠ 10) (sp : b.toNat ≠ 32)
    (w : WordOK e word) (r : Rest e done line) :
    WordOK (onByteStmt.run e) (word ++ [b]) ∧ Rest (onByteStmt.run e) done line := by
  have run : onByteStmt.run e = onLetter.run e := by
    simp [onByteStmt, Stmt.run, isNL, isSP, hb, nl, sp]
  rw [run]
  have keep : ∀ j, 7 ≤ j → onLetter.run e j = e j := Stmt.run_under (by decide)
  refine ⟨?_, (Rest.congr keep).2 r⟩
  have tx : tabX (onLetter.run e) = tabX e := funext fun i => by unfold tabX; rw [keep _ (by omega)]
  have tz : tabZ (onLetter.run e) = tabZ e := funext fun i => by unfold tabZ; rw [keep _ (by omega)]
  have hm : min word.length 63 < 64 := by omega
  obtain ⟨w1, w2, w3, w4, w5⟩ := w
  have small : b.toNat < 256 := b.isLt
  have m63 : min (e 1) 63 = min word.length 63 := by omega
  unfold WordOK
  rw [tx, tz, decimal_snoc, binary_snoc, wsyn_snoc, heavy_snoc, List.length_append, List.length_singleton]
  simp only [bv_eq (show 49 < 256 by omega), part, tabX, tabZ]
  have cases : b.toNat = 88 ∨ b.toNat = 89 ∨ b.toNat = 90 ∨ (b.toNat ≠ 88 ∧ b.toNat ≠ 89 ∧ b.toNat ≠ 90) := by omega
  rcases cases with h | h | h | h <;>
    simp [onLetter, Stmt.run, Env.set, Expr.eval, xish, zish, anyOf, pauliLetter, placeE, hb, h, xishB, zishB,
      ← w4, m63, w1, w2, w3, w5, hm, beq_toNat]
  all_goals
    generalize top = T at *
    generalize big = B at *
    omega

/-! ## The end of a word -/

@[simp] theorem ite_one_zero {p : Prop} [Decidable p] : ((if p then 1 else 0) = 0) ↔ ¬p := by
  by_cases h : p <;> simp [h]

theorem run_yes {c : Expr} {a b : Stmt} {env : Env} (h : c.eval env ≠ 0) : (ite c a b).run env = a.run env := by
  simp [Stmt.run, h]
theorem run_no {c : Expr} {a b : Stmt} {env : Env} (h : c.eval env = 0) : (ite c a b).run env = b.run env := by
  simp [Stmt.run, h]

theorem tabX_low {X : Env} {j v : Nat} (h : j < 28) : tabX (X.set j v) = tabX X :=
  funext fun i => by unfold tabX; split <;> simp [Env.set] <;> omega
theorem tabZ_low {X : Env} {j v : Nat} (h : j < 92) : tabZ (X.set j v) = tabZ X :=
  funext fun i => by unfold tabZ; split <;> simp [Env.set] <;> omega
theorem tabX_at {X : Env} {c v : Nat} (h : c < 64) : tabX (X.set (28 + c) v) = fun i => if i = c then v else tabX X i :=
  funext fun i => by unfold tabX; by_cases hi : i = c <;> simp [Env.set, hi, h] <;> split <;> simp_all <;> omega
theorem tabZ_at {X : Env} {c v : Nat} (h : c < 64) : tabZ (X.set (92 + c) v) = fun i => if i = c then v else tabZ X i :=
  funext fun i => by unfold tabZ; by_cases hi : i = c <;> simp [Env.set, hi, h] <;> split <;> simp_all <;> omega
theorem tabX_high {X : Env} {c v : Nat} : tabX (X.set (92 + c) v) = tabX X :=
  funext fun i => by unfold tabX; split <;> simp [Env.set] <;> omega

theorem reset_low (X : Env) : (reset.run X) 1 = 0 ∧ (reset.run X) 2 = 0 ∧ (reset.run X) 3 = 0 ∧
    (reset.run X) 4 = 0 ∧ (reset.run X) 5 = 0 := by
  simp [reset, Stmt.run, Env.set, Expr.eval]

theorem wordOK_reset (X : Env) : WordOK (reset.run X) [] := by
  have ⟨a, b, c, d, f⟩ := reset_low X
  refine ⟨by simp [a], by simp [b, decimal], by simp [c, binary], by simp [d, wsyn, xorUpTo], by simp [f, heavy, Pauli.count]⟩

theorem rest_reset {X : Env} {done line} : Rest (reset.run X) done line ↔ Rest X done line :=
  Rest.congr (Stmt.run_under (by decide))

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

theorem len_of_min {l x : Nat} (h : min l 255 = x) (small : x ≤ 63) : l = x := by omega

theorem cap_succ {l x : Nat} (h : x = min l big) : min (x + 1) big = min (l + 1) big := by
  rw [h]; generalize big = B; omega

theorem pass_at {e : Env} (pass : ∀ k ∈ checkList, ∃ c ∈ k, c.eval e = 0) (i : Nat) (h : i < checkList.length) :
    ∃ c ∈ checkList[i], c.eval e = 0 := pass _ (List.getElem_mem h)

theorem space_ok {word : Word} {done line} (hb : e 0 = 32) (w : WordOK e word) (r : Rest e done line)
    (pass : ∀ k ∈ checkList, ∃ c ∈ k, c.eval e = 0) :
    WordOK (onByteStmt.run e) [] ∧ Rest (onByteStmt.run e) done (line ++ [word]) := by
  have run : onByteStmt.run e = reset.run ((wordEnd.run e).set 8 (min (wordEnd.run e 8 + 1) 255)) := by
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
      simp only [tabX_low (show 8 < 28 by omega), tabZ_low (show 8 < 92 by omega), tabX_low (show 10 < 28 by omega),
        tabZ_low (show 10 < 92 by omega)]
      simp [Env.set, h9, h8, rstart, w2]
      exact ⟨(rstart h9).2.2, rearly (by omega)⟩
    · have we : wordEnd.run e = e.set 11 (e 2) := by
        rw [wordEnd, run_yes (by simp [h9, Expr.eval]), run_no (by simp [h8, Expr.eval]), run_yes (by simp [h8, Expr.eval])]; rfl
      rw [we]; clear we
      unfold Rest
      simp only [tabX_low (show 8 < 28 by omega), tabZ_low (show 8 < 92 by omega), tabX_low (show 11 < 28 by omega),
        tabZ_low (show 11 < 92 by omega)]
      have one : line.length = 1 := by omega
      have h0 := (rhead0 h9).1 (by omega)
      simp [Env.set, h9, h8, rstart h9, w2, line_snoc_lt (show 0 < line.length by omega), h0, one]
      exact ⟨(rstart h9).2.2, rearly (by omega)⟩
  · have h8 : e 8 = 0 := by omega
    have hd := rhead (by omega)
    have hc := rcols (by omega)
    have hl := rcol h9
    have c13 : e 13 < 64 := by have a1 := hl.2.1; have a2 := hd.2.2.2.2.1; clear rlisted; omega
    have we : wordEnd.run e = e.set (28 + e 13) (e 3) := by
      rw [wordEnd, run_no (by simp [h9, Expr.eval]), run_yes (by simp [h9, Expr.eval]), run_yes (by simp [h8, Expr.eval]),
        run_writeTab 28 (by omega) _ _ List.nodup_range, if_pos (List.mem_range.2 c13)]
    have nil : line = [] := List.eq_nil_of_length_eq_zero (by omega)
    subst nil
    rw [we]; clear we
    unfold Rest
    simp only [tabX_low (show 8 < 28 by omega), tabZ_low (show 8 < 92 by omega), tabX_at c13,
      tabZ_low (show 28 + e 13 < 92 by omega)]
    have k : e 1 = e 11 := c9.elim (fun h => absurd h9 h) id
    have mlen : word.length = e 11 := len_of_min (w1.symm.trans k) (Nat.le_succ_of_le hd.2.2.2.2.2.1)
    have bin : binary word ≤ top := binary_le (by rw [mlen]; exact hd.2.2.2.2.2.1)
    have r20 : ∀ w, w ≤ 7 → (e.set (28 + e 13) (e 3)) (20 + w) = e (20 + w) := fun w hw => by simp [Env.set]; omega
    simp [Env.set, h9, h8, hc.1, mlen, Nat.min_eq_left bin, w3, hl.1, hl.2.1, r20]
    refine ⟨rearly (by omega), hd, fun i hi => ?_, fun w hw => ?_⟩
    · rw [if_neg (by omega)]; exact hc.2.1 i hi
    · rw [if_neg (by omega)]; exact hc.2.2 w hw
  · have h8 : e 8 = 0 := by omega
    have we : wordEnd.run e = ((e.set 14 (e 4)).set 15 (e 5)).set 16 (e 1) := by
      rw [wordEnd, run_no (by simp [h9, Expr.eval]), run_no (by simp [h9, Expr.eval]), when, run_yes (by simp [h9, Expr.eval]),
        when, run_yes (by simp [h8, Expr.eval])]; rfl
    have nil : line = [] := List.eq_nil_of_length_eq_zero (by omega)
    subst nil
    rw [we]; clear we
    unfold Rest
    simp only [tabX_low (show 8 < 28 by omega), tabZ_low (show 8 < 92 by omega), tabX_low (show 14 < 28 by omega),
      tabZ_low (show 14 < 92 by omega), tabX_low (show 15 < 28 by omega), tabZ_low (show 15 < 92 by omega),
      tabX_low (show 16 < 28 by omega), tabZ_low (show 16 < 92 by omega)]
    have r20 : ∀ w, e (20 + w) = (((e.set 14 (e 4)).set 15 (e 5)).set 16 (e 1)) (20 + w) := fun w => by simp [Env.set]
    have hd := rhead (by omega)
    have hc := rcols (by omega)
    have hb2 := rbody (by omega)
    simp [Env.set, h9, h8, ← w4, w5, w1, hb2]
    refine ⟨hd, ⟨fun i hi => hc.2.1 i (by omega), fun w hw => ?_⟩, ?_⟩
    · rw [← hb2.1]; exact hc.2.2 w hw
    · obtain ⟨n, hn, L, hL⟩ := rlisted (by omega)
      subst hn
      exact ⟨L, hL⟩

/-! ## The end of a line -/

theorem small_big : 64 ≤ big := by unfold big; decide

theorem min_small {x y : Nat} (h : min x big = y) (s : y ≤ 63) : x = y := by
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

theorem newline_ok {word : Word} {done line} (hb : e 0 = 10) (w : WordOK e word) (r : Rest e done line)
    (pass : ∀ k ∈ checkList, ∃ c ∈ k, c.eval e = 0) :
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
  have c11 := pass_at pass 11 (by decide)
  simp only [checkList, List.getElem_cons_succ, List.getElem_cons_zero] at c0 c3 c4 c5 c6 c7 c8 c9 c10 c11
  simp [isSP, endw, isNL, hb, Expr.eval] at c0 c3 c4 c5 c6 c7 c8 c9 c10 c11
  have p3 : e 9 = 0 ∨ e 9 = 1 ∨ e 9 = 2 := by clear rlisted; omega
  have len : line.length = e 8 := by
    clear rlisted rcols rsaved rcol rhead rhead0 rstart rbody c3 c4 c5 c6 c7 c8 c9 c10 c11 pass
    rcases p3 with h | h | h
    · have := r0len h; omega
    · have := r1len (by omega); omega
    · have := r1len (by omega); omega
  rcases p3 with h9 | h9 | h9
  · have h8 : e 8 = 2 := c3.resolve_left (fun h => h h9)
    have two : line.length = 2 := len.trans h8
    have b10 : e 10 ≤ 63 := c4.resolve_left (fun h => h h9)
    have b11 : e 11 ≤ 62 := c5.resolve_left (fun h => h h9)
    have b12 : e 2 ≤ 7 := c6.resolve_left (fun h => h h9)
    clear c3 c4 c5 c6 c7 c8 c9 c10 c11 pass
    have we : wordEnd.run e = e.set 12 (e 2) := by
      rw [wordEnd, run_yes (by simp [h9, Expr.eval]), run_no (by simp [h8, Expr.eval]), run_no (by simp [h8, Expr.eval])]
      rfl
    rw [we]; clear we
    have ⟨d0, ns, fs⟩ := rstart h9
    subst d0
    have hd := rhead0 h9
    have n10 : e 10 = decimal (line.getD 0 []) := (min_small (hd.1 (by rw [two]; decide)).symm b10).symm
    have n11 : e 11 = decimal (line.getD 1 []) :=
      (min_small (hd.2 (by rw [two]; decide)).symm (Nat.le_trans b11 (by decide))).symm
    have n12 : e 2 = decimal word := (min_small w2.symm (Nat.le_trans b12 (by decide))).symm
    have le : lineEnd.run (e.set 12 (e 2)) = (e.set 12 (e 2)).set 9 (if e 10 = 0 then 2 else 1) := by
      rw [lineEnd, run_yes (by simp [Env.set, h9, Expr.eval])]
      by_cases hn : e 10 = 0
      · rw [run_no (by simp [Env.set, hn, Expr.eval])]; simp [hn, Stmt.run, Expr.eval]
      · rw [run_yes (by simp [Env.set, hn, Expr.eval])]; simp [hn, Stmt.run, Expr.eval]
    rw [le]; clear le
    unfold Rest
    simp only [tabX_low (show 8 < 28 by omega), tabZ_low (show 8 < 92 by omega), tabX_low (show 9 < 28 by omega),
      tabZ_low (show 9 < 92 by omega), tabX_low (show 12 < 28 by omega), tabZ_low (show 12 < 92 by omega)]
    have c00 : cell [line ++ [word]] 0 0 = line.getD 0 [] := line_snoc_lt (by omega)
    have c01 : cell [line ++ [word]] 0 1 = line.getD 1 [] := line_snoc_lt (by omega)
    have c02 : cell [line ++ [word]] 0 2 = word := by
      have := line_snoc_end (line := line) (w := word); rw [two] at this; exact this
    simp only [List.nil_append] at c00 c01 c02 ⊢
    have t0 : ∀ w, total 0 w = 1 := fun w => rfl
    have one : (1 : Nat) = min 1 big := by have := small_big; omega
    by_cases hn : e 10 = 0
    · simp only [Env.set, hn, ns, c00, c01, c02, ← n10, ← n11, ← n12, h9, t0, fs]
      simp
      have r := rearly (by omega)
      refine ⟨⟨b11, b12⟩, fun w hw => by rw [fs w hw, t0]; exact one, [], by simp, by simp, by simp [r.2], by simp⟩
    · simp only [Env.set, hn, ns, c00, c01, c02, ← n10, ← n11, ← n12, h9, t0, fs]
      simp
      exact ⟨rearly (by omega), ⟨b10, b11, b12⟩, fun w hw => by rw [fs w hw, t0]; exact one, Nat.pos_of_ne_zero hn⟩
  · have h8 : e 8 = 1 := c7.resolve_left (fun h => h h9)
    have k : e 1 = e 11 := c8.resolve_left (fun h => h h9)
    clear c0 c3 c4 c5 c6 c7 c8 c9 c10 c11 pass
    have one : line.length = 1 := len.trans h8
    have hd := rhead (by omega)
    have hc := rcols (by omega)
    have hl := rcol h9
    clear rlisted rsaved rhead0 rstart rbody rcols rcol rhead
    have c13 : e 13 < 64 := by have a1 := hl.2.1; have a2 := hd.2.2.2.2.1; omega
    have mlen : word.length = e 11 := len_of_min (w1.symm.trans k) (Nat.le_succ_of_le hd.2.2.2.2.2.1)
    have bin : binary word ≤ top := binary_le (by rw [mlen]; exact hd.2.2.2.2.2.1)
    have we : wordEnd.run e = e.set (92 + e 13) (e 3) := by
      rw [wordEnd, run_no (by simp [h9, Expr.eval]), run_yes (by simp [h9, Expr.eval]), run_no (by simp [h8, Expr.eval]),
        run_writeTab 92 (by omega) _ _ List.nodup_range, if_pos (List.mem_range.2 c13)]
    rw [we]; clear we
    generalize hE2 : (grow [7, 6, 5, 4, 3, 2, 1]).run (e.set (92 + e 13) (e 3)) = E2
    have g : ∀ j, j < 21 → E2 j = e j := fun j hj => by
      rw [← hE2, grow_keep _ _ (.inl hj)]; simp [Env.set]; omega
    have gx : tabX E2 = tabX e := by
      rw [← tabX_high (X := e) (c := e 13) (v := e 3), ← hE2]
      funext i; unfold tabX; split
      · exact grow_keep _ _ (.inr (by omega))
      · rfl
    have gz : tabZ E2 = fun i => if i = e 13 then e 3 else tabZ e i := by
      rw [← tabZ_at c13, ← hE2]
      funext i; unfold tabZ; split
      · exact grow_keep _ _ (.inr (by omega))
      · rfl
    have gF : ∀ w, w ≤ 7 → E2 (20 + w) = min (total (e 13 + 1) w) big := by
      intro w hw
      rw [← hE2, grow_at _ w hw]
      have e20 : ∀ v, v ≤ 7 → (e.set (92 + e 13) (e 3)) (20 + v) = e (20 + v) := fun v hv => by simp [Env.set]; omega
      by_cases w0 : w = 0
      · subst w0; rw [if_pos rfl, e20 0 (by omega), hc.2.2 0 (by omega), total_zero, total_zero]
      · rw [if_neg w0, e20 w hw, show 19 + w = 20 + (w - 1) by omega, e20 (w - 1) (by omega), hc.2.2 w hw,
          hc.2.2 (w - 1) (by omega)]
        exact total_step _ _ (by omega)
    have le : lineEnd.run (e.set (92 + e 13) (e 3)) =
        if e 13 + 1 = e 10 then (E2.set 13 (e 13 + 1)).set 9 2 else E2.set 13 (e 13 + 1) := by
      rw [lineEnd, run_no (by simp [Env.set, h9, Expr.eval]), run_yes (by simp [Env.set, h9, Expr.eval])]
      show (Stmt.seq (set 13 (cap (add (V 13) (const 1)) 255)) (when (eqE (V 13) (V 10)) (set 9 (const 2)))).run
        ((grow [7, 6, 5, 4, 3, 2, 1]).run (e.set (92 + e 13) (e 3))) = _
      rw [hE2]
      have m : min (e 13 + 1) 255 = e 13 + 1 := by omega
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
        (if i = e 13 then e 3 else tabZ e i) = binary (cell (done ++ [line ++ [word]]) (i + 1) 1) ∧
        (cell (done ++ [line ++ [word]]) (i + 1) 0).length = decimal (cell done 0 1) ∧
        (cell (done ++ [line ++ [word]]) (i + 1) 1).length = decimal (cell done 0 1) := by
      intro i hi
      rw [← d11]
      by_cases hic : i = e 13
      · subst hic
        rw [if_pos rfl, cnew0, cnew1, w3, Nat.min_eq_left bin]
        exact ⟨tl.1, rfl, tl.2, mlen⟩
      · rw [if_neg hic, cold i 0 (by omega), cold i 1 (by omega)]
        exact hc.2.1 i (by omega)
    have lt : e 13 + 1 ≤ decimal (cell done 0 0) := by rw [← d10]; exact hl.2.1
    have r := rearly (by omega)
    by_cases hf : e 13 + 1 = e 10
    · rw [if_pos hf]
      unfold Rest
      simp only [tabX_low (show 8 < 28 by omega), tabZ_low (show 8 < 92 by omega), tabX_low (show 9 < 28 by omega),
        tabZ_low (show 9 < 92 by omega), tabX_low (show 13 < 28 by omega), tabZ_low (show 13 < 92 by omega), gx, gz]
      simp [Env.set, g 10 (by omega), g 11 (by omega), g 12 (by omega), g 17 (by omega), g 18 (by omega), gF, c0j, cold,
        cnew0, cnew1, d10, d11, d12, b10, b11, b12]
      refine ⟨⟨d10 ▸ b10, d11 ▸ b11, d12 ▸ b12⟩, ⟨lt, colFact, gF⟩, ⟨d10 ▸ hf, by rw [← d10, ← hf, dl]; exact Nat.le_refl _⟩, [],
        by simp, by simp, by simp [r.2], by simp⟩
    · rw [if_neg hf]
      unfold Rest
      simp only [tabX_low (show 8 < 28 by omega), tabZ_low (show 8 < 92 by omega),
        tabX_low (show 13 < 28 by omega), tabZ_low (show 13 < 92 by omega), gx, gz]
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
      have we : wordEnd.run e = ((e.set 14 (e 4)).set 15 (e 5)).set 16 (e 1) := by
        rw [wordEnd, run_no (by simp [h9, Expr.eval]), run_no (by simp [h9, Expr.eval]), when,
          run_yes (by simp [h9, Expr.eval]), when, run_yes (by simp [h8, Expr.eval])]; rfl
      rw [we]; clear we
      have le : lineEnd.run (((e.set 14 (e 4)).set 15 (e 5)).set 16 (e 1)) =
          ((((e.set 14 (e 4)).set 15 (e 5)).set 16 (e 1)).set 19 (e 2)).set 9 3 := by
        rw [lineEnd, run_no (by simp [Env.set, h9, Expr.eval]), run_no (by simp [Env.set, h9, Expr.eval]), when,
          run_yes (by simp [Env.set, h9, Expr.eval]), run_no (by simp [Env.set, h8, Expr.eval])]
        simp [Stmt.run, Expr.eval, Env.set]
      rw [le]; clear le
      unfold Rest
      simp only [tabX_low (show 8 < 28 by omega), tabZ_low (show 8 < 92 by omega), tabX_low (show 9 < 28 by omega),
        tabZ_low (show 9 < 92 by omega), tabX_low (show 19 < 28 by omega), tabZ_low (show 19 < 92 by omega),
        tabX_low (show 14 < 28 by omega), tabZ_low (show 14 < 92 by omega), tabX_low (show 15 < 28 by omega),
        tabZ_low (show 15 < 92 by omega), tabX_low (show 16 < 28 by omega), tabZ_low (show 16 < 92 by omega)]
      have r20 : ∀ w, e (20 + w) = (((((e.set 14 (e 4)).set 15 (e 5)).set 16 (e 1)).set 19 (e 2)).set 9 3).set 8 0 (20 + w) :=
        fun w => by simp [Env.set]
      simp [Env.set, c0j, colFact, hb2]
      refine ⟨hd.2, ⟨fun i hi => colFact i (by omega), fun w hw => by rw [← hb2.1]; exact hc.2.2 w hw⟩, by omega, ?_⟩
      obtain ⟨n, hn, L, hL⟩ := rlisted (by omega)
      subst hn
      exact ⟨L, hL⟩
    · -- a Pauli
      have s16 : e 16 = e 10 := (c9.resolve_left (fun h => h h9)).resolve_left (fun h => h h8)
      have s15 : e 15 ≤ e 12 := (c10.resolve_left (fun h => h h9)).resolve_left (fun h => h h8)
      have s17 : e 17 ≤ e 14 := (c11.resolve_left (fun h => h h9)).resolve_left (fun h => h h8)
      have ⟨v14, v15, v16⟩ := rsaved h9 (by omega)
      have we : wordEnd.run e = e := by
        rw [wordEnd, run_no (by simp [h9, Expr.eval]), run_no (by simp [h9, Expr.eval]), when,
          run_yes (by simp [h9, Expr.eval]), when, run_no (by simp [h8, Expr.eval])]; rfl
      rw [we]; clear we
      have le : lineEnd.run e = (e.set 17 (e 14 + 1)).set 18 (min (e 18 + 1) big) := by
        rw [lineEnd, run_no (by simp [h9, Expr.eval]), run_no (by simp [h9, Expr.eval]), when,
          run_yes (by simp [h9, Expr.eval]), run_yes (by simp [h8, Expr.eval])]
        simp [Stmt.run, Expr.eval, Env.set]
      rw [le]; clear le
      unfold Rest
      simp only [tabX_low (show 8 < 28 by omega), tabZ_low (show 8 < 92 by omega), tabX_low (show 17 < 28 by omega),
        tabZ_low (show 17 < 92 by omega), tabX_low (show 18 < 28 by omega), tabZ_low (show 18 < 92 by omega)]
      have r20 : ∀ w, e (20 + w) = (((e.set 17 (e 14 + 1)).set 18 (min (e 18 + 1) big)).set 8 0) (20 + w) :=
        fun w => by simp [Env.set]
      have b10 := hd.2.2.2.2.1
      have b12 := hd.2.2.2.2.2.2
      clear c0 c3 c4 c5 c6 c7 c8 c9 c10 c11 pass
      obtain ⟨n, hn, L, sorted, small, count, below⟩ := rlisted (by omega)
      subst hn
      simp [Env.set, c0j, colFact, hb2, h9]
      have plen : (line.getD 0 []).length = e 10 := len_of_min (v16.symm.trans s16) b10
      have key : natSyn (tabX e) (tabZ e) (pauliOf (e 10) (line.getD 0 [])) = e 14 := by
        rw [v14, wsyn_natSyn _ _ _ plen b10]
      refine ⟨hd.2, ⟨fun i hi => colFact i (by omega), fun w hw => by rw [← hb2.1]; exact hc.2.2 w hw⟩, by omega,
        L ++ [pauliOf (e 10) (line.getD 0 [])], ?_, ?_, ?_, ?_⟩
      · rw [List.pairwise_append]
        refine ⟨sorted, List.pairwise_singleton _ _, fun a ha b hb => ?_⟩
        simp only [List.mem_singleton] at hb
        subst hb
        rw [key]; have := below a ha; omega
      · intro p hp
        simp only [List.mem_append, List.mem_singleton] at hp
        rcases hp with hp | rfl
        · exact small p hp
        · rw [weight_pauliOf _ plen]
          have := v15; omega
      · rw [List.length_append, List.length_singleton]; exact cap_succ count
      · intro p hp
        simp only [List.mem_append, List.mem_singleton] at hp
        rcases hp with hp | rfl
        · have := below p hp; omega
        · rw [key]; omega

/-! ## Every byte -/

theorem onByteStmt_keeps : onByteStmt.keeps 7 = true := by decide +kernel

theorem step_inv {env : Env} {s : Split} (h : Inv env s) (b : Byte) : Inv (checker.onByte env b) (s.read b) := by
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
    rw [same]
    rw [same] at k7
    have ⟨w, r⟩ := h.2 (by rw [← e0 7 (by omega)]; exact o7)
    have w' := (WordOK.congr e0).2 w
    have r' := (Rest.congr fun j hj => e0 j (by omega)).2 r
    have hb : (env.set 0 b.toNat) 0 = b.toNat := by simp [Env.set]
    have small : b.toNat < 256 := b.isLt
    by_cases nl : b.toNat = 10
    · have : s.read b = ⟨s.done ++ [s.line ++ [s.word]], [], []⟩ := by
        simp [Split.read, (bv_eq (show 10 < 256 by omega)).2 nl]
      rw [this]
      exact newline_ok (hb.trans nl) w' r' pass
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
        exact letter_ok hb nl sp w' r'

theorem inv_fold : ∀ (input : List Byte) (env : Env) (s : Split), Inv env s →
    Inv (input.foldl checker.onByte env) (input.foldl Split.read s)
  | [], _, _, h => h
  | b :: rest, env, s, h => inv_fold rest _ _ (step_inv h b)

theorem inv_start : Inv checker.start Split.start := by
  have st : ∀ i, checker.start i = (checkerVars.getD i (0, 0)).1 := fun _ => rfl
  refine ⟨by rw [st]; decide, fun _ => ⟨?_, ?_⟩⟩
  · refine ⟨?_, ?_, ?_, ?_, ?_⟩ <;> simp only [st] <;>
      simp [Split.start, decimal, binary, wsyn, xorUpTo, heavy, Pauli.count] <;> decide
  · have F : ∀ w, w ≤ 7 → checker.start (20 + w) = 1 := by
      intro w hw; rw [st]
      rcases (show w = 0 ∨ w = 1 ∨ w = 2 ∨ w = 3 ∨ w = 4 ∨ w = 5 ∨ w = 6 ∨ w = 7 by omega) with
        h | h | h | h | h | h | h | h <;> subst h <;> decide
    have v8 : checker.start 8 = 0 := by rw [st]; decide
    have v9 : checker.start 9 = 0 := by rw [st]; decide
    have v13 : checker.start 13 = 0 := by rw [st]; decide
    have v17 : checker.start 17 = 0 := by rw [st]; decide
    have v18 : checker.start 18 = 0 := by rw [st]; decide
    unfold Rest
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
  have ⟨_, r⟩ := inv.2 b1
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
