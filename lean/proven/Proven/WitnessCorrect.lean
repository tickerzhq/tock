-- SPDX-License-Identifier: Apache-2.0
module

public import Proven.Witness
public import Proven.CheckerCorrect

/-! The proof that a 1 from the witness checker means what `Proven/Witness.lean` says: the rows commute with one
another, and some Pauli of weight at most `2 * halfOf input + 1` is a logical operator for them. -/

@[expose] public section
namespace X86.Count
open Proven.Distance Proven.Distance.Pauli Expr Stmt

variable {env e : Env} {b : Letter}

/-! ## What the variables hold -/

def tabXW (env : Env) (i : Nat) : Nat := if i < 256 then env (WX + i) else 0
def tabZW (env : Env) (i : Nat) : Nat := if i < 256 then env (WZ + i) else 0

def nb (c : Bool) : Nat := if c then 1 else 0

/-- The product of the letters of `w` with those of `P`, as the checker counts it. -/
def wOmega (P w : Word) : Nat := xorUpTo w.length fun i =>
  (nb (xishB (P.getD i 0#8)) * nb (zishB (w.getD i 0#8))) ^^^ (nb (zishB (P.getD i 0#8)) * nb (xishB (w.getD i 0#8)))

def bitL (c : Bool) : Letter := if c then 49#8 else 48#8

/-- Column `i` of the row lines `rs`: one bit for each, the X part (`xishB`) or the Z part (`zishB`). -/
def colW (f : Letter → Bool) (rs : List Word) (i : Nat) : Word := rs.map fun r => bitL (f (r.getD i 0#8))

/-- The first `k` row lines. -/
def rowsDone (done : List (List Word)) (n k : Nat) : List Word := (List.range k).map fun s => cell done (n + 3 + s) 0

/-- Column `i` with the row line being read, if it has come that far. -/
def colNow (f : Letter → Bool) (rs : List Word) (w : Word) (i : Nat) : Word :=
  colW f rs i ++ if i < w.length then [bitL (f (w.getD i 0#8))] else []

def WordOKW (env : Env) (done : List (List Word)) (w : Word) : Prop :=
  env 1 = min w.length long ∧ env 2 = min (decimal w) big ∧ env 4 = min (binary w) top ∧
  env 3 = wsyn (tabXW env) (tabZW env) w ∧ env 5 = min (heavy w) long ∧
  (env 9 ≠ 3 → env 6 = 0) ∧ (2 ≤ env 9 → w.length ≤ env 10) ∧
  (env 9 = 2 → ∀ i, i < w.length →
    env (WPX + i) = nb (xishB (w.getD i 0#8)) ∧ env (WPZ + i) = nb (zishB (w.getD i 0#8))) ∧
  (env 9 = 3 → env 6 = wOmega (cell done (env 10 + 1) 0) w) ∧
  (env 9 = 4 → ∀ i, i < env 10 →
    env (WCX + i) = binary (colNow xishB (rowsDone done (env 10) (env 14)) w i) ∧
    env (WCZ + i) = binary (colNow zishB (rowsDone done (env 10) (env 14)) w i)) ∧
  (env 9 = 4 → env 14 + 1 = env 11 → ∀ i, i < w.length →
    binary (colNow xishB (rowsDone done (env 10) (env 14)) w i) = tabZW env i ∧
    binary (colNow zishB (rowsDone done (env 10) (env 14)) w i) = tabXW env i)

def HeadW (env : Env) (done : List (List Word)) : Prop :=
  done ≠ [] ∧ env 10 = decimal (cell done 0 0) ∧ env 11 = decimal (cell done 0 1) ∧ env 12 = decimal (cell done 0 2) ∧
  1 ≤ env 10 ∧ env 10 ≤ 256 ∧ 1 ≤ env 11 ∧ env 11 ≤ 62 ∧ env 12 ≤ 255

def TabsW (env : Env) (done : List (List Word)) (k : Nat) : Prop :=
  ∀ i, i < k → tabXW env i = binary (cell done (i + 1) 0) ∧ tabZW env i = binary (cell done (i + 1) 1) ∧
    (cell done (i + 1) 0).length = env 11 ∧ (cell done (i + 1) 1).length = env 11

def PLineW (env : Env) (done : List (List Word)) : Prop :=
  (cell done (env 10 + 1) 0).length = env 10 ∧ wsyn (tabXW env) (tabZW env) (cell done (env 10 + 1) 0) = 0 ∧
  heavy (cell done (env 10 + 1) 0) ≤ 2 * env 12 + 1 ∧
  ∀ i, i < env 10 → env (WPX + i) = nb (xishB ((cell done (env 10 + 1) 0).getD i 0#8)) ∧
    env (WPZ + i) = nb (zishB ((cell done (env 10 + 1) 0).getD i 0#8))

def QLineW (env : Env) (done : List (List Word)) : Prop :=
  (cell done (env 10 + 2) 0).length = env 10 ∧ wsyn (tabXW env) (tabZW env) (cell done (env 10 + 2) 0) = 0 ∧
  wOmega (cell done (env 10 + 1) 0) (cell done (env 10 + 2) 0) = 1

def RLinesW (env : Env) (done : List (List Word)) (k : Nat) : Prop :=
  ∀ s, s < k → (cell done (env 10 + 3 + s) 0).length = env 10 ∧
    wsyn (tabXW env) (tabZW env) (cell done (env 10 + 3 + s) 0) = 0

def MatchW (env : Env) (done : List (List Word)) (k : Nat) : Prop :=
  ∀ i, i < env 10 → binary (colW xishB (rowsDone done (env 10) k) i) = tabZW env i ∧
    binary (colW zishB (rowsDone done (env 10) k) i) = tabXW env i

def RestW (env : Env) (done : List (List Word)) (line : List Word) : Prop :=
  env 8 = min line.length long ∧ env 9 ≤ 5 ∧
  (env 9 ≤ 3 → env 14 = 0 ∧ ∀ i, i < 256 → env (WCX + i) = 0 ∧ env (WCZ + i) = 0) ∧
  (env 9 = 0 → done = [] ∧ line.length ≤ 2 ∧ env 13 = 0 ∧
    (1 ≤ line.length → env 10 = min (decimal (line.getD 0 [])) big) ∧
    (2 ≤ line.length → env 11 = min (decimal (line.getD 1 [])) big)) ∧
  (1 ≤ env 9 → HeadW env done ∧ env 13 ≤ env 10 ∧ TabsW env done (env 13)) ∧
  (env 9 = 1 → line.length ≤ 1 ∧ done.length = env 13 + 1 ∧ env 13 < env 10 ∧
    (1 ≤ line.length → tabXW env (env 13) = binary (line.getD 0 []) ∧ (line.getD 0 []).length = env 11)) ∧
  (2 ≤ env 9 → line = [] ∧ env 13 = env 10 ∧ done.length = env 10 + 1 + min (env 9 - 2) 2 + env 14) ∧
  (3 ≤ env 9 → PLineW env done) ∧
  (4 ≤ env 9 → QLineW env done ∧ RLinesW env done (env 14)) ∧
  (env 9 = 4 → env 14 < env 11) ∧
  (env 9 = 5 → env 14 = env 11 ∧ MatchW env done (env 14))

/-- Every variable is within its bound, and, while the witness is whole, the variables hold what the input read
so far says. -/
def InvW (env : Env) (s : Split) : Prop :=
  Within witness.vars.length witness.most env ∧ env 7 ≤ 1 ∧
    (env 7 = 1 → WordOKW env s.done s.word ∧ RestW env s.done s.line)

/-! ## Running the statements -/

theorem wReset_run (X : Env) (j : Nat) : wReset.run X j = if 1 ≤ j ∧ j ≤ 6 then 0 else X j := by
  simp only [wReset, Stmt.run, Env.set, Expr.eval]
  by_cases h1 : j = 1 <;> by_cases h2 : j = 2 <;> by_cases h3 : j = 3 <;> by_cases h4 : j = 4 <;>
    by_cases h5 : j = 5 <;> by_cases h6 : j = 6 <;> simp [h1, h2, h3, h4, h5, h6] <;> omega

theorem eval_placeE : placeE.eval e = min (e 1) 255 := rfl

/-- An expression that reads no variable from `lo` to `hi`, wherever it reads. -/
def Expr.avoids (lo hi : Nat) : Expr → Bool
  | .const _ => true
  | .var i => decide (i < lo) || decide (hi ≤ i)
  | .add a b | .sub a b | .mul a b | .xor a b => a.avoids lo hi && b.avoids lo hi
  | .isZero a | .cap a _ => a.avoids lo hi
  | .get base i => decide (hi ≤ base) && i.avoids lo hi

theorem eval_avoids {lo hi : Nat} {E : Env} : ∀ {x : Expr}, x.avoids lo hi = true →
    (∀ j, (j < lo ∨ hi ≤ j) → E j = e j) → x.eval E = x.eval e
  | .const _, _, _ => rfl
  | .var i, h, agree => by
    simp only [Expr.avoids, Bool.or_eq_true, decide_eq_true_eq] at h
    exact agree i h
  | .add a b, h, agree | .sub a b, h, agree | .mul a b, h, agree | .xor a b, h, agree => by
    simp only [Expr.avoids, Bool.and_eq_true] at h
    simp only [Expr.eval, eval_avoids h.1 agree, eval_avoids h.2 agree]
  | .isZero a, h, agree | .cap a _, h, agree => by
    simp only [Expr.avoids] at h
    simp only [Expr.eval, eval_avoids h agree]
  | .get base i, h, agree => by
    simp only [Expr.avoids, Bool.and_eq_true, decide_eq_true_eq] at h
    simp only [Expr.eval, eval_avoids h.2 agree]
    exact agree _ (Or.inr (by omega))

theorem set_out {X : Env} {i j v : Nat} (h : j ≠ i) : X.set i v j = X j := by simp [Env.set, h]
theorem set_at {X : Env} {i v : Nat} : X.set i v i = v := by simp [Env.set]

/-- The first four writes of a letter: to 3, 5, 2 and 4. -/
def letterHead (e : Env) : Env :=
  (((e.set 3 (wsynE.eval e)).set 5 (min (e 5 + (anyOf [xish, zish]).eval e) long)).set 2
    (min (e 2 * 10 + (e 0 - 48)) big)).set 4 (min (e 4 * 2 + (byteIs 49).eval e) top)

theorem letterHead_at (e : Env) (i : Nat) : letterHead e i = if i = 4 then min (e 4 * 2 + (byteIs 49).eval e) top
    else if i = 2 then min (e 2 * 10 + (e 0 - 48)) big else if i = 5 then min (e 5 + (anyOf [xish, zish]).eval e) long
    else if i = 3 then wsynE.eval e else e i := by
  simp only [letterHead, Env.set]

theorem letterHead_out (e : Env) (i : Nat) (h : i < 2 ∨ 6 ≤ i) : letterHead e i = e i := by
  rw [letterHead_at, if_neg (by omega), if_neg (by omega), if_neg (by omega), if_neg (by omega)]

/-- What a letter does, by the part of the file. -/
def letterTail (e : Env) : Env :=
  if e 9 = 2 then Env.set (Env.set (letterHead e) (WPX + min (e 1) 255) (xish.eval e)) (WPZ + min (e 1) 255) (zish.eval e)
  else if e 9 = 3 then Env.set (letterHead e) 6 (womE.eval e)
  else if e 9 = 4 then Env.set (Env.set (letterHead e) (WCX + min (e 1) 255) ((colE WCX xish).eval e)) (WCZ + min (e 1) 255)
    ((colE WCZ zish).eval e)
  else letterHead e

theorem wOnLetter_run (e : Env) : wOnLetter.run e = (letterTail e).set 1 (min (e 1 + 1) long) := by
  have agree : ∀ i, (i < 2 ∨ 6 ≤ i) → letterHead e i = e i := letterHead_out e
  have run : wOnLetter.run e = let F := (ite (eqE (V 9) (const 2)) (seq (setAt WPX placeE xish) (setAt WPZ placeE zish))
      (ite (eqE (V 9) (const 3)) (set 6 womE)
      (when (eqE (V 9) (const 4)) (seq (setAt WCX placeE (colE WCX xish)) (setAt WCZ placeE (colE WCZ zish)))))).run (letterHead e)
      F.set 1 (min (F 1 + 1) long) := by
    have s1 : (anyOf [xish, zish]).eval (e.set 3 (wsynE.eval e)) = (anyOf [xish, zish]).eval e :=
      eval_avoids (lo := 3) (hi := 4) (by decide) fun i hi => set_out (by omega)
    simp only [wOnLetter, Stmt.run, Expr.eval, eval_V, s1, letterHead]
    rfl
  rw [run]
  have ev : ∀ x : Expr, x.avoids 2 6 = true → x.eval (letterHead e) = x.eval e := fun x h => eval_avoids h agree
  have e1 : letterHead e 1 = e 1 := agree 1 (by omega)
  have ph : ∀ k, (eqE (V 9) (const k)).eval (letterHead e) = if e 9 = k then 1 else 0 := fun k => by
    rw [ev _ (by simp [Expr.avoids, eqE, V]), eval_eqE]; simp [beq_toNat, Expr.eval]
  have y : ∀ k, e 9 = k → (eqE (V 9) (const k)).eval (letterHead e) ≠ 0 := fun k h => by rw [ph]; simp [h]
  have n : ∀ k, ¬ e 9 = k → (eqE (V 9) (const k)).eval (letterHead e) = 0 := fun k h => by rw [ph]; simp [h]
  unfold letterTail
  by_cases p2 : e 9 = 2
  · rw [run_yes (y 2 p2), if_pos p2]
    simp only [Stmt.run, Expr.eval, eval_placeE]
    rw [ev xish (by decide), e1]
    have pz : zish.eval ((letterHead e).set (WPX + min (e 1) 255) (xish.eval e)) = zish.eval e :=
      (eval_avoids (lo := WPX) (hi := WPX + 256) (by decide) fun i hi =>
        set_out (by simp only [WPX] at hi ⊢; omega)).trans (ev _ (by decide))
    have p1 : ((letterHead e).set (WPX + min (e 1) 255) (xish.eval e)) 1 = e 1 := by
      rw [set_out (by simp only [WPX]; omega), e1]
    have q1 : (((letterHead e).set (WPX + min (e 1) 255) (xish.eval e)).set (WPZ + min (e 1) 255) (zish.eval e)) 1 = e 1 := by
      rw [set_out (by simp only [WPZ]; omega), p1]
    rw [p1, pz, q1]
  by_cases p3 : e 9 = 3
  · rw [run_no (n 2 p2), run_yes (y 3 p3), if_neg p2, if_pos p3]
    simp only [Stmt.run]
    rw [ev womE (by decide), set_out (show (1 : Nat) ≠ 6 by decide), e1]
  by_cases p4 : e 9 = 4
  · rw [run_no (n 2 p2), run_no (n 3 p3), when, run_yes (y 4 p4),
      if_neg p2, if_neg p3, if_pos p4]
    simp only [Stmt.run, Expr.eval, eval_placeE]
    have px : (colE WCX xish).eval (letterHead e) = (colE WCX xish).eval e := ev _ (by decide)
    rw [px, e1]
    have pz : (colE WCZ zish).eval ((letterHead e).set (WCX + min (e 1) 255) ((colE WCX xish).eval e)) =
        (colE WCZ zish).eval e :=
      (eval_avoids (lo := WCX) (hi := WCX + 256) (by decide) fun i hi =>
        set_out (by simp only [WCX] at hi ⊢; omega)).trans (ev _ (by decide))
    have p1 : ((letterHead e).set (WCX + min (e 1) 255) ((colE WCX xish).eval e)) 1 = e 1 := by
      rw [set_out (by simp only [WCX]; omega), e1]
    have q1 : (((letterHead e).set (WCX + min (e 1) 255) ((colE WCX xish).eval e)).set (WCZ + min (e 1) 255)
        ((colE WCZ zish).eval e)) 1 = e 1 := by
      rw [set_out (by simp only [WCZ]; omega), p1]
    rw [p1, pz, q1]
  · rw [run_no (n 2 p2), run_no (n 3 p3), when, run_no (n 4 p4),
      if_neg p2, if_neg p3, if_neg p4]
    simp only [Stmt.run]
    rw [e1]

/-! ## Facts used at every byte -/

theorem wpass_at {e : Env} (pass : ∀ k ∈ wCheckList, ∃ c ∈ k, c.eval e = 0) (i : Nat) (h : i < wCheckList.length) :
    ∃ c ∈ wCheckList[i], c.eval e = 0 := pass _ (List.getElem_mem h)

theorem eval_wsynE : wsynE.eval e = e 3 ^^^ ((xish.eval e * e (WX + min (e 1) 255)) ^^^
    (zish.eval e * e (WZ + min (e 1) 255))) := rfl
theorem eval_womE : womE.eval e = e 6 ^^^ ((e (WPX + min (e 1) 255) * zish.eval e) ^^^
    (e (WPZ + min (e 1) 255) * xish.eval e)) := rfl
theorem eval_colE {base : Nat} {x : Expr} : (colE base x).eval e = min (e (base + min (e 1) 255) * 2 + x.eval e) top := rfl

theorem dec_step {x D c B : Nat} (h : x = min D B) : min (x * 10 + c) B = min (10 * D + c) B := by omega
theorem bin_step {x D c B : Nat} (h : x = min D B) (hc : c ≤ 1) : min (x * 2 + c) B = min (2 * D + c) B := by omega
theorem one_step {x L B : Nat} (h : x = min L B) : min (x + 1) B = min (L + 1) B := by omega

theorem nb_le (c : Bool) : nb c ≤ 1 := by cases c <;> decide

theorem bitL_49 (c : Bool) : (if bitL c = 49#8 then 1 else 0) = nb c := by cases c <;> decide

theorem colW_length (f : Letter → Bool) (rs : List Word) (i : Nat) : (colW f rs i).length = rs.length := by
  simp [colW]

theorem rowsDone_length (done : List (List Word)) (n k : Nat) : (rowsDone done n k).length = k := by
  simp [rowsDone]

theorem colW_snoc (f : Letter → Bool) (rs : List Word) (r : Word) (i : Nat) :
    colW f (rs ++ [r]) i = colW f rs i ++ [bitL (f (r.getD i 0#8))] := by
  simp [colW]

theorem bitL_dec (c : Bool) : decide (bitL c = 49#8) = c := by cases c <;> decide

theorem bit_colW (f : Letter → Bool) (rs : List Word) (i s : Nat) (h : s < rs.length) :
    bit (colW f rs i) s = f ((rs.getD s []).getD i 0#8) := by
  simp only [bit, colW, List.getD_eq_getElem?_getD, List.getElem?_map, List.getElem?_eq_getElem h, Option.map_some,
    Option.getD_some]
  exact bitL_dec _

/-- One more bit of a column, as the checker takes it in. -/
theorem col_step (x : Word) (c : Bool) (small : x.length < 62) :
    min (binary x * 2 + nb c) top = binary (x ++ [bitL c]) := by
  rw [binary_snoc, bitL_49]
  have := binary_lt x
  have : 2 ^ x.length ≤ 2 ^ 61 := Nat.pow_le_pow_right (by omega) (by omega)
  have := nb_le c
  simp only [top]
  omega

theorem binary_small (w : Word) (h : w.length ≤ 62) : binary w ≤ top := by
  have := binary_lt w
  have : 2 ^ w.length ≤ 2 ^ 62 := Nat.pow_le_pow_right (by omega) h
  simp only [top]; omega

theorem tabW_same {E : Env} (h : ∀ j, 16 ≤ j → j < 528 → E j = e j) : tabXW E = tabXW e ∧ tabZW E = tabZW e := by
  constructor <;> funext i <;> simp only [tabXW, tabZW] <;> split <;> (try rfl) <;>
    exact h _ (by simp only [WX, WZ]; omega) (by simp only [WX, WZ]; omega)

theorem wOmega_snoc (P w : Word) : wOmega P (w ++ [b]) = wOmega P w ^^^
    ((nb (xishB (P.getD w.length 0#8)) * nb (zishB b)) ^^^ (nb (zishB (P.getD w.length 0#8)) * nb (xishB b))) := by
  unfold wOmega
  rw [List.length_append, List.length_singleton, xorUpTo_succ, getD_snoc_end]
  congr 1
  exact xorUpTo_congr _ _ _ fun i hi => by rw [getD_snoc_lt hi]

theorem nb_xish (hb : e 0 = b.toNat) : xish.eval e = nb (xishB b) := eval_xish hb
theorem nb_zish (hb : e 0 = b.toNat) : zish.eval e = nb (zishB b) := eval_zish hb

/-- `RestW` reads 8 to 14 and the tables; the X and Z parts of P from the line of Q on; the columns only before
the rows. -/
theorem RestW.transfer {E : Env} {done line} (low : ∀ j, 7 ≤ j → j < 528 → E j = e j)
    (px : 3 ≤ e 9 → ∀ j, 528 ≤ j → j < 1040 → E j = e j) (cx : e 9 ≤ 3 → ∀ j, 1040 ≤ j → j < 1552 → E j = e j)
    (r : RestW e done line) : RestW E done line := by
  have ⟨tx, tz⟩ := tabW_same (E := E) (e := e) fun j h1 h2 => low j (by omega) h2
  obtain ⟨r1, r2, r3, r4, r5, r6, r7, r8, r9, r10, r11⟩ := r
  have l : ∀ j, 7 ≤ j → j < 16 → E j = e j := fun j a c => low j a (by omega)
  unfold RestW HeadW TabsW PLineW QLineW RLinesW MatchW at *
  rw [tx, tz, l 8 (by omega) (by omega), l 9 (by omega) (by omega), l 10 (by omega) (by omega),
    l 11 (by omega) (by omega), l 12 (by omega) (by omega), l 13 (by omega) (by omega), l 14 (by omega) (by omega)]
  refine ⟨r1, r2, fun h => ⟨(r3 h).1, fun i hi => ?_⟩, r4, r5, r6, r7, fun h => ?_, r9, r10, r11⟩
  · rw [cx h _ (by simp only [WCX]; omega) (by simp only [WCX]; omega),
      cx h _ (by simp only [WCZ]; omega) (by simp only [WCZ]; omega)]
    exact (r3 h).2 i hi
  · obtain ⟨a, c, d, f⟩ := r8 h
    refine ⟨a, c, d, fun i hi => ?_⟩
    have := (r5 (by omega)).1.2.2.2.2.2.1
    rw [px h _ (by simp only [WPX]; omega) (by simp only [WPX]; omega),
      px h _ (by simp only [WPZ]; omega) (by simp only [WPZ]; omega)]
    exact f i hi

/-! ## One letter -/

theorem tail_at (e : Env) (j : Nat) : letterTail e j =
    if e 9 = 2 ∧ j = WPZ + min (e 1) 255 then zish.eval e
    else if e 9 = 2 ∧ j = WPX + min (e 1) 255 then xish.eval e
    else if e 9 = 3 ∧ j = 6 then womE.eval e
    else if e 9 = 4 ∧ j = WCZ + min (e 1) 255 then (colE WCZ zish).eval e
    else if e 9 = 4 ∧ j = WCX + min (e 1) 255 then (colE WCX xish).eval e
    else letterHead e j := by
  have h1 := Nat.min_le_right (e 1) 255
  unfold letterTail
  by_cases p2 : e 9 = 2
  · simp only [p2, if_true, Env.set, true_and, show ¬ (2 : Nat) = 3 by decide, show ¬ (2 : Nat) = 4 by decide,
      false_and, if_false]
  by_cases p3 : e 9 = 3
  · simp only [p3, if_true, Env.set, true_and, show ¬ (3 : Nat) = 2 by decide, show ¬ (3 : Nat) = 4 by decide,
      false_and, if_false]
  by_cases p4 : e 9 = 4
  · simp only [p4, if_true, Env.set, true_and, show ¬ (4 : Nat) = 2 by decide, show ¬ (4 : Nat) = 3 by decide,
      false_and, if_false]
  · simp [p2, p3, p4]

/-- What a letter leaves in each variable. -/
structure LetterVals (e E : Env) : Prop where
  v1 : E 1 = min (e 1 + 1) long
  v2 : E 2 = min (e 2 * 10 + (e 0 - 48)) big
  v3 : E 3 = wsynE.eval e
  v4 : E 4 = min (e 4 * 2 + (byteIs 49).eval e) top
  v5 : E 5 = min (e 5 + (anyOf [xish, zish]).eval e) long
  v6 : E 6 = if e 9 = 3 then womE.eval e else e 6
  mid : ∀ j, 7 ≤ j → j < 528 → E j = e j
  px : ∀ i, i < 256 → E (WPX + i) = if e 9 = 2 ∧ i = min (e 1) 255 then xish.eval e else e (WPX + i)
  pz : ∀ i, i < 256 → E (WPZ + i) = if e 9 = 2 ∧ i = min (e 1) 255 then zish.eval e else e (WPZ + i)
  cx : ∀ i, i < 256 → E (WCX + i) = if e 9 = 4 ∧ i = min (e 1) 255 then (colE WCX xish).eval e else e (WCX + i)
  cz : ∀ i, i < 256 → E (WCZ + i) = if e 9 = 4 ∧ i = min (e 1) 255 then (colE WCZ zish).eval e else e (WCZ + i)

theorem letter_vals (e : Env) : LetterVals e (wOnLetter.run e) := by
  rw [wOnLetter_run]
  have h1 := Nat.min_le_right (e 1) 255
  have T := tail_at e
  have H := letterHead_at e
  refine ⟨by simp [Env.set], ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · rw [set_out (by decide), T, H]; simp [WPX, WPZ, WCX, WCZ, lit_ne_add]
  · rw [set_out (by decide), T, H]; simp [WPX, WPZ, WCX, WCZ, lit_ne_add]
  · rw [set_out (by decide), T, H]; simp [WPX, WPZ, WCX, WCZ, lit_ne_add]
  · rw [set_out (by decide), T, H]; simp [WPX, WPZ, WCX, WCZ, lit_ne_add]
  · rw [set_out (by decide), T, H]
    by_cases p : e 9 = 3 <;> simp [p, WPX, WPZ, WCX, WCZ, lit_ne_add]
  · intro j a c
    rw [set_out (by omega), T, if_neg (by simp only [WPZ]; omega), if_neg (by simp only [WPX]; omega),
      if_neg (by omega), if_neg (by simp only [WCZ]; omega), if_neg (by simp only [WCX]; omega),
      letterHead_out e j (by omega)]
  · intro i hi
    rw [set_out (by simp only [WPX]; omega), T, if_neg (by simp only [WPX, WPZ]; omega)]
    by_cases c : e 9 = 2 ∧ i = min (e 1) 255
    · rw [if_pos ⟨c.1, by rw [c.2]⟩, if_pos c]
    · rw [if_neg (fun q => c ⟨q.1, by simp only [WPX] at q; omega⟩), if_neg c, if_neg (by simp only [WPX, WPZ, WCX, WCZ]; omega),
        if_neg (by simp only [WPX, WCZ]; omega), if_neg (by simp only [WPX, WCX]; omega),
        letterHead_out e _ (by simp only [WPX]; omega)]
  · intro i hi
    rw [set_out (by simp only [WPZ]; omega), T]
    by_cases c : e 9 = 2 ∧ i = min (e 1) 255
    · rw [if_pos ⟨c.1, by rw [c.2]⟩, if_pos c]
    · rw [if_neg (fun q => c ⟨q.1, by simp only [WPZ] at q; omega⟩), if_neg (by simp only [WPX, WPZ]; omega),
        if_neg (by simp only [WPX, WPZ, WCX, WCZ]; omega), if_neg (by simp only [WPZ, WCZ]; omega), if_neg (by simp only [WPZ, WCX]; omega),
        letterHead_out e _ (by simp only [WPZ]; omega), if_neg c]
  · intro i hi
    rw [set_out (by simp only [WCX]; omega), T, if_neg (by simp only [WCX, WPZ]; omega), if_neg (by simp only [WCX, WPX]; omega),
      if_neg (by simp only [WPX, WPZ, WCX, WCZ]; omega), if_neg (by simp only [WCX, WCZ]; omega)]
    by_cases c : e 9 = 4 ∧ i = min (e 1) 255
    · rw [if_pos ⟨c.1, by rw [c.2]⟩, if_pos c]
    · rw [if_neg (fun q => c ⟨q.1, by simp only [WCX] at q; omega⟩), if_neg c, letterHead_out e _ (by simp only [WCX]; omega)]
  · intro i hi
    rw [set_out (by simp only [WCZ]; omega), T, if_neg (by simp only [WCZ, WPZ]; omega), if_neg (by simp only [WCZ, WPX]; omega),
      if_neg (by simp only [WPX, WPZ, WCX, WCZ]; omega)]
    by_cases c : e 9 = 4 ∧ i = min (e 1) 255
    · rw [if_pos ⟨c.1, by rw [c.2]⟩, if_pos c]
    · rw [if_neg (fun q => c ⟨q.1, by simp only [WCZ] at q; omega⟩), if_neg (by simp only [WCX, WCZ]; omega),
        letterHead_out e _ (by simp only [WCZ]; omega), if_neg c]

theorem letter_okW {word : Word} {done line} (hb : e 0 = b.toNat) (nl : b.toNat ≠ 10) (sp : b.toNat ≠ 32)
    (w : WordOKW e done word) (r : RestW e done line) (pass : ∀ k ∈ wCheckList, ∃ c ∈ k, c.eval e = 0) :
    WordOKW (wOnByte.run e) done (word ++ [b]) ∧ RestW (wOnByte.run e) done line := by
  have run : wOnByte.run e = wOnLetter.run e := by
    simp [wOnByte, Stmt.run, isNL, isSP, hb, nl, sp]
  rw [run]
  have V := letter_vals e
  generalize wOnLetter.run e = E at V
  obtain ⟨v1, v2, v3, v4, v5, v6, vmid, vpx, vpz, vcx, vcz⟩ := V
  have ⟨tx, tz⟩ := tabW_same (E := E) (e := e) fun j h1 h2 => vmid j (by omega) h2
  have m9 : E 9 = e 9 := vmid 9 (by omega) (by omega)
  have m10 : E 10 = e 10 := vmid 10 (by omega) (by omega)
  have m11 : E 11 = e 11 := vmid 11 (by omega) (by omega)
  have m14 : E 14 = e 14 := vmid 14 (by omega) (by omega)
  refine ⟨?_, RestW.transfer vmid (fun h i a c => ?_) (fun h i a c => ?_) r⟩
  rotate_left
  · obtain ⟨k, hk, rfl | rfl⟩ : ∃ k, k < 256 ∧ (i = WPX + k ∨ i = WPZ + k) := by
      by_cases q : i < WPZ
      · exact ⟨i - WPX, by simp only [WPX, WPZ] at *; omega, .inl (by simp only [WPX] at *; omega)⟩
      · exact ⟨i - WPZ, by simp only [WPX, WPZ] at *; omega, .inr (by simp only [WPZ] at *; omega)⟩
    · rw [vpx k hk, if_neg (by omega)]
    · rw [vpz k hk, if_neg (by omega)]
  · obtain ⟨k, hk, rfl | rfl⟩ : ∃ k, k < 256 ∧ (i = WCX + k ∨ i = WCZ + k) := by
      by_cases q : i < WCZ
      · exact ⟨i - WCX, by simp only [WCX, WCZ] at *; omega, .inl (by simp only [WCX] at *; omega)⟩
      · exact ⟨i - WCZ, by simp only [WCX, WCZ] at *; omega, .inr (by simp only [WCZ] at *; omega)⟩
    · rw [vcx k hk, if_neg (by omega)]
    · rw [vcz k hk, if_neg (by omega)]
  obtain ⟨w1, w2, w3, w4, w5, w6, wlen, wp, wq, wc, wlast⟩ := w
  have c13 := wpass_at pass 13 (by decide)
  simp only [wCheckList, List.getElem_cons_succ, List.getElem_cons_zero] at c13
  simp [letter, endw, isSP, isNL, hb, nl, sp, Expr.eval] at c13
  have small : b.toNat < 256 := b.isLt
  have hx := nb_xish (e := e) hb
  have hz := nb_zish (e := e) hb
  -- In P, Q and the rows, a letter comes before place n, so its place is its length.
  have early : 2 ≤ e 9 → word.length < e 10 ∧ min (e 1) 255 = word.length := by
    intro h
    have r5 := (r.2.2.2.2.1 (by omega)).1.2.2.2.2.2.1
    have key : ∀ (L e1 e10 : Nat), e1 = min L long → e1 < e10 → e10 ≤ 256 → L < e10 ∧ min e1 255 = L := by
      intros; simp only [long] at *; omega
    exact key _ _ _ w1 (c13.resolve_left (by omega)) r5
  have n256 : 1 ≤ e 9 → e 10 ≤ 256 := fun h => (r.2.2.2.2.1 h).1.2.2.2.2.2.1
  unfold WordOKW
  rw [m9, m10, m11, m14, tx, tz, decimal_snoc, binary_snoc, wsyn_snoc, heavy_snoc, List.length_append, List.length_singleton]
  refine ⟨by rw [v1]; exact one_step w1, by rw [v2, hb]; exact dec_step w2, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · rw [v4, bit_eval hb]; exact bin_step w3 (by split <;> omega)
  · have m1 : min (e 1) 255 = min word.length 255 := by rw [w1]; simp only [long]; omega
    rw [v3, eval_wsynE, w4, hx, hz, m1]
    simp only [part, tabXW, tabZW, if_pos (show min word.length 255 < 256 by omega), nb]
    cases xishB b <;> cases zishB b <;> simp
  · rw [v5, w5, eval_heavy hb]; simp only [long]; split <;> omega
  · intro h; rw [v6, if_neg h]; exact w6 h
  · intro h; have := (early h).1; omega
  · intro h i hi
    have ⟨_, pl⟩ := early (by omega)
    have := n256 (by omega)
    rw [vpx i (by omega), vpz i (by omega)]
    by_cases at_end : i = word.length
    · subst at_end
      rw [if_pos ⟨h, pl.symm⟩, if_pos ⟨h, pl.symm⟩, getD_snoc_end, hx, hz]; exact ⟨rfl, rfl⟩
    · have lt : i < word.length := by omega
      rw [if_neg (fun q => at_end (by omega)), if_neg (fun q => at_end (by omega)), getD_snoc_lt lt]
      exact wp h i lt
  · intro h
    have ⟨lt, pl⟩ := early (by omega)
    rw [v6, if_pos h, eval_womE, wq h, wOmega_snoc, pl, hx, hz]
    have ⟨pa, _, _, pd⟩ := r.2.2.2.2.2.2.2.1 (by omega)
    rw [(pd _ lt).1, (pd _ lt).2]
  · intro h i hi
    have ⟨lt, pl⟩ := early (by omega)
    have k62 : e 14 < 62 := by have := r.2.2.2.2.2.2.2.2.2.1 h; have := (r.2.2.2.2.1 (by omega)).1.2.2.2.2.2.2.2.1; omega
    have := n256 (by omega)
    rw [vcx i (by omega), vcz i (by omega)]
    by_cases at_end : i = word.length
    · subst at_end
      rw [if_pos ⟨h, pl.symm⟩, if_pos ⟨h, pl.symm⟩, eval_colE, eval_colE, pl, (wc h _ hi).1, (wc h _ hi).2, hx, hz]
      simp only [colNow, Nat.lt_irrefl, if_false, List.append_nil, List.length_append, List.length_singleton,
        show word.length < word.length + 1 by omega, if_true, getD_snoc_end]
      rw [col_step _ _ (by rw [colW_length, rowsDone_length]; exact k62),
        col_step _ _ (by rw [colW_length, rowsDone_length]; exact k62)]
      exact ⟨rfl, rfl⟩
    · rw [if_neg (fun q => at_end (by omega)), if_neg (fun q => at_end (by omega)), (wc h _ hi).1, (wc h _ hi).2]
      have same : ∀ f, colNow f (rowsDone done (e 10) (e 14)) word i = colNow f (rowsDone done (e 10) (e 14)) (word ++ [b]) i := by
        intro f
        simp only [colNow, List.length_append, List.length_singleton]
        by_cases lt' : i < word.length
        · rw [if_pos lt', if_pos (by omega), getD_snoc_lt lt']
        · rw [if_neg lt', if_neg (by omega)]
      rw [same, same]
      exact ⟨rfl, rfl⟩
  · intro h last i hi
    have ⟨lt, pl⟩ := early (by omega)
    have k62 : e 14 < 62 := by have := r.2.2.2.2.2.2.2.2.2.1 h; have := (r.2.2.2.2.1 (by omega)).1.2.2.2.2.2.2.2.1; omega
    by_cases at_end : i = word.length
    · subst at_end
      have c19 := wpass_at pass 19 (by decide)
      have c20 := wpass_at pass 20 (by decide)
      simp only [wCheckList, List.getElem_cons_succ, List.getElem_cons_zero] at c19 c20
      simp [letter, endw, isSP, isNL, hb, nl, sp, Expr.eval] at c19 c20
      simp only [colNow, Nat.lt_irrefl, if_false, List.append_nil, List.length_append, List.length_singleton,
        show word.length < word.length + 1 by omega, if_true, getD_snoc_end]
      rw [← col_step _ _ (by rw [colW_length, rowsDone_length]; exact k62),
        ← col_step _ _ (by rw [colW_length, rowsDone_length]; exact k62)]
      have cw := wc h _ (by omega)
      simp only [colNow, Nat.lt_irrefl, if_false, List.append_nil] at cw
      rw [← cw.1, ← cw.2, ← hx, ← hz, ← pl]
      simp only [tabXW, tabZW, if_pos (show word.length < 256 by omega), ← pl]
      rw [if_pos (by omega), if_pos (by omega)]
      have a := (c19.resolve_left (fun q => q h)).resolve_left (fun q => q last)
      have z := (c20.resolve_left (fun q => q h)).resolve_left (fun q => q last)
      rw [eval_colE, eval_placeE] at a z
      exact ⟨a, z⟩
    · have lt' : i < word.length := by omega
      have same : ∀ f, colNow f (rowsDone done (e 10) (e 14)) word i = colNow f (rowsDone done (e 10) (e 14)) (word ++ [b]) i := by
        intro f
        simp only [colNow, List.length_append, List.length_singleton]
        rw [if_pos lt', if_pos (by omega), getD_snoc_lt lt']
      rw [← same, ← same]
      exact wlast h last i lt'

/-! ## The end of a word -/

set_option hygiene false in
/-- `omega` without the hypotheses it trips on. -/
macro "wo" : tactic => `(tactic| ((try clear w2) <;> (try clear w3) <;> (try clear w4) <;> (try clear w5) <;>
  (try clear wp) <;> (try clear wq) <;> (try clear wc) <;> (try clear wlast) <;> (try clear r7) <;> (try clear r8) <;>
  (try clear r9) <;> (try clear r10) <;> (try clear r11) <;> (try clear r5) <;> (try clear hd) <;>
  (try clear r3) <;> (try clear r4) <;> (try clear r6) <;> (try clear wlen) <;> (try clear w6) <;> (try clear h10) <;>
  (try clear h11) <;> omega))

theorem reset_mid (X : Env) (j : Nat) (h : 7 ≤ j) : wReset.run X j = X j := by rw [wReset_run, if_neg (by omega)]

theorem wordOKW_reset (X : Env) (done : List (List Word))
    (cx : X 9 = 4 → ∀ i, i < X 10 → X (WCX + i) = binary (colW xishB (rowsDone done (X 10) (X 14)) i) ∧
      X (WCZ + i) = binary (colW zishB (rowsDone done (X 10) (X 14)) i)) :
    WordOKW (wReset.run X) done [] := by
  have r := wReset_run X
  have m : ∀ j, 7 ≤ j → wReset.run X j = X j := reset_mid X
  have ⟨tx, tz⟩ := tabW_same (E := wReset.run X) (e := X) fun j h1 _ => m j (by omega)
  unfold WordOKW
  rw [m 9 (by omega), m 10 (by omega), m 11 (by omega), m 14 (by omega), tx, tz]
  refine ⟨by rw [r]; simp, by rw [r]; simp [decimal], by rw [r]; simp [binary], by rw [r]; simp [wsyn, xorUpTo],
    by rw [r]; simp [heavy, Pauli.count], fun _ => by rw [r]; simp, fun _ => by simp, fun _ i hi => by simp at hi,
    fun _ => by rw [r]; simp [wOmega, xorUpTo], fun h i hi => ?_, fun _ _ i hi => by simp at hi⟩
  rw [m _ (by simp only [WCX]; omega), m _ (by simp only [WCZ]; omega)]
  simp only [colNow, List.length_nil, Nat.not_lt_zero, if_false, List.append_nil]
  exact cx h i hi

theorem restW_reset {X : Env} {done line} (r : RestW X done line) : RestW (wReset.run X) done line :=
  RestW.transfer (fun j h _ => reset_mid X j h) (fun _ j h _ => reset_mid X j (by omega))
    (fun _ j h _ => reset_mid X j (by omega)) r

theorem space_okW {word : Word} {done line} (hb : e 0 = 32) (w : WordOKW e done word) (r : RestW e done line)
    (pass : ∀ k ∈ wCheckList, ∃ c ∈ k, c.eval e = 0) :
    WordOKW (wOnByte.run e) done [] ∧ RestW (wOnByte.run e) done (line ++ [word]) := by
  have run : wOnByte.run e = wReset.run ((wWordEnd.run e).set 8 (min (wWordEnd.run e 8 + 1) long)) := by
    rw [wOnByte, run_no (by simp [isNL, hb]), run_yes (by simp [isSP, hb])]
    rfl
  rw [run]
  clear run
  have c0 := wpass_at pass 0 (by decide)
  have c1 := wpass_at pass 1 (by decide)
  have c2 := wpass_at pass 2 (by decide)
  have c3 := wpass_at pass 3 (by decide)
  have c11 := wpass_at pass 11 (by decide)
  simp only [wCheckList, List.getElem_cons_succ, List.getElem_cons_zero] at c0 c1 c2 c3 c11
  simp [isSP, endw, isNL, hb, Expr.eval] at c0 c1 c2 c3 c11
  obtain ⟨w1, w2, w3, w4, w5, w6, wlen, wp, wq, wc, wlast⟩ := w
  obtain ⟨r1, r2, r3, r4, r5, r6, r7, r8, r9, r10, r11⟩ := r
  have p01 : e 9 = 0 ∨ e 9 = 1 := by wo
  refine ⟨wordOKW_reset _ _ fun h => ?_, restW_reset ?_⟩
  · exfalso
    have : wWordEnd.run e 9 = e 9 := by
      rcases p01 with p | p
      · rw [wWordEnd, run_yes (by simp [p, Expr.eval])]
        by_cases a : e 8 = 0
        · rw [run_yes (by simp [a, Expr.eval])]; simp [Stmt.run, Env.set]
        · rw [run_no (by simp [a, Expr.eval])]
          by_cases c : e 8 = 1
          · rw [run_yes (by simp [c, Expr.eval])]; simp [Stmt.run, Env.set]
          · rw [run_no (by simp [c, Expr.eval])]; simp [Stmt.run, Env.set]
      · rw [wWordEnd, run_no (by simp [p, Expr.eval]), when, run_yes (by simp [p, Expr.eval])]
        by_cases a : e 8 = 0
        · rw [run_yes (by simp [a, Expr.eval])]
          show (e.set (WX + min (e 13) 255) (e 4)) 9 = e 9
          exact set_out (by simp only [WX] ; wo)
        · rw [run_no (by simp [a, Expr.eval])]
          show (e.set (WZ + min (e 13) 255) (e 4)) 9 = e 9
          exact set_out (by simp only [WZ] ; wo)
    rw [set_out (show (9 : Nat) ≠ 8 by decide), this] at h
    omega
  · have len : line.length = e 8 := by
      rcases p01 with p | p
      · have := (r4 p).2.1; simp only [long] at r1 ; wo
      · have := (r6 p).1; simp only [long] at r1 ; wo
    rcases p01 with p | p
    · have h8 : e 8 = 0 ∨ e 8 = 1 := by wo
      rcases h8 with h8 | h8
      · have we : wWordEnd.run e = e.set 10 (e 2) := by
          rw [wWordEnd, run_yes (by simp [p, Expr.eval]), run_yes (by simp [h8, Expr.eval])]; rfl
        rw [we]
        have nil : line = [] := List.eq_nil_of_length_eq_zero (by wo)
        subst nil
        have r4' := r4 p
        unfold RestW
        simp only [Env.set, show (9 : Nat) ≠ 8 by decide, show (9 : Nat) ≠ 10 by decide, if_false, p, h8]
        simp [WCX, WCZ, w2, r4'.2.2.1, long, (r3 (by wo)).1]
        exact ⟨fun i hi => (r3 (by wo)).2 i hi, r4'.1⟩
      · have we : wWordEnd.run e = e.set 11 (e 2) := by
          rw [wWordEnd, run_yes (by simp [p, Expr.eval]), run_no (by simp [h8, Expr.eval]),
            run_yes (by simp [h8, Expr.eval])]; rfl
        rw [we]
        have r4' := r4 p
        have one : line.length = 1 := by wo
        unfold RestW
        simp only [Env.set, show (9 : Nat) ≠ 8 by decide, show (9 : Nat) ≠ 11 by decide, if_false, p, h8]
        simp [WCX, WCZ, w2, r4'.1, r4'.2.2.1, long, (r3 (by wo)).1, one,
          line_snoc_lt (show 0 < line.length by wo), r4'.2.2.2.1 (by wo)]
        exact fun i hi => (r3 (by wo)).2 i hi
    · have h8 : e 8 = 0 := by wo
      have hd := (r5 (by wo)).1
      have r6' := r6 p
      have c13 : e 13 < 256 := by have := hd.2.2.2.2.2.1 ; wo
      have we : wWordEnd.run e = e.set (WX + e 13) (e 4) := by
        rw [wWordEnd, run_no (by simp [p, Expr.eval]), when, run_yes (by simp [p, Expr.eval]),
          run_yes (by simp [h8, Expr.eval])]
        show e.set (WX + min (e 13) 255) (e 4) = _
        rw [Nat.min_eq_left (by wo)]
      rw [we]
      have nil : line = [] := List.eq_nil_of_length_eq_zero (by wo)
      subst nil
      have mlen : word.length = e 11 := by
        have k := c11.resolve_left (fun q => q p)
        have := hd.2.2.2.2.2.2.2.1
        simp only [long] at w1 ; wo
      have bin : e 4 = binary word := by
        rw [w3, Nat.min_eq_left (binary_small word (by have := hd.2.2.2.2.2.2.2.1 ; wo))]
      -- Only the table of X changes, at the qubit of this line.
      have lo : ∀ j, j < WX → ((e.set (WX + e 13) (e 4)).set 8 (min (e 8 + 1) long)) j = (e.set 8 (min (e 8 + 1) long)) j :=
        fun j hj => by simp only [Env.set]; split <;> (try rfl); rw [if_neg (by wo)]
      have tz : tabZW ((e.set (WX + e 13) (e 4)).set 8 (min (e 8 + 1) long)) = tabZW e := by
        funext i; simp only [tabZW, Env.set]; split <;> (try rfl)
        rw [if_neg (by simp only [WZ] ; wo), if_neg (by simp only [WX, WZ] ; wo)]
      have w8 : (e.set (WX + e 13) (e 4)) 8 = e 8 := set_out (by simp only [WX]; wo)
      rw [w8]
      have tx : tabXW ((e.set (WX + e 13) (e 4)).set 8 (min (e 8 + 1) long)) = fun i => if i = e 13 then e 4 else tabXW e i := by
        funext i; simp only [tabXW, Env.set]
        by_cases hi : i = e 13
        · subst hi; rw [if_pos c13, if_neg (by simp only [WX] ; wo), if_pos rfl, if_pos rfl]
        · rw [if_neg hi]; split <;> (try rfl)
          rw [if_neg (by simp only [WX] ; wo), if_neg (by wo)]
      have cxs : ∀ j, WX + 256 ≤ j → ((e.set (WX + e 13) (e 4)).set 8 (min (e 8 + 1) long)) j = e j := fun j hj => by
        simp only [Env.set]; rw [if_neg (by simp only [WX] at hj ; wo), if_neg (by wo)]
      have x8 : ((e.set (WX + e 13) (e 4)).set 8 (min (e 8 + 1) long)) 8 = min (e 8 + 1) long := set_at
      have xk : ∀ k, 9 ≤ k → k ≤ 14 → ((e.set (WX + e 13) (e 4)).set 8 (min (e 8 + 1) long)) k = e k := fun k a c => by
        rw [lo k (by simp only [WX]; wo), set_out (by wo)]
      generalize ((e.set (WX + e 13) (e 4)).set 8 (min (e 8 + 1) long)) = X at x8 xk tx tz cxs
      unfold RestW HeadW TabsW
      rw [tx, tz, x8, xk 9 (by wo) (by wo), xk 10 (by wo) (by wo), xk 11 (by wo) (by wo), xk 12 (by wo) (by wo),
        xk 13 (by wo) (by wo), xk 14 (by wo) (by wo), p]
      refine ⟨by simp [h8, long], by wo, fun _ => ⟨(r3 (by wo)).1, fun i hi => ?_⟩, fun h => absurd h (by wo),
        fun _ => ⟨?_, (r5 (by wo)).2.1, fun i hi => ?_⟩, fun _ => ⟨by simp, r6'.2.1, r6'.2.2.1, fun _ => ?_⟩,
        fun h => absurd h (by wo), fun h => absurd h (by wo), fun h => absurd h (by wo),
        fun h => absurd h (by wo), fun h => absurd h (by wo)⟩
      · rw [cxs _ (by simp only [WX, WCX] ; wo), cxs _ (by simp only [WX, WCZ] ; wo)]
        exact (r3 (by wo)).2 i hi
      · exact hd
      · show (if i = e 13 then e 4 else tabXW e i) = _ ∧ _
        rw [if_neg (by wo)]; exact (r5 (by wo)).2.2 i hi
      · simp [bin, mlen]

/-! ## The end of a line -/

theorem rowsDone_snoc {done : List (List Word)} {n k : Nat} {w : Word} (h : done.length = n + 3 + k) :
    rowsDone (done ++ [[w]]) n (k + 1) = rowsDone done n k ++ [w] := by
  simp only [rowsDone, List.range_succ, List.map_append, List.map_cons, List.map_nil]
  congr 1
  · apply List.map_congr_left
    intro s hs
    rw [cell_snoc (by simp at hs; omega)]
  · rw [← h, cell_last]; rfl

theorem colNow_full (f : Letter → Bool) (rs : List Word) (w : Word) (i : Nat) (h : i < w.length) :
    colNow f rs w i = colW f (rs ++ [w]) i := by
  simp [colNow, colW_snoc, h]

theorem newline_run (hb : e 0 = 10) : wOnByte.run e = wReset.run ((wLineEnd.run (wWordEnd.run e)).set 8 0) := by
  rw [wOnByte, run_yes (by simp [isNL, hb])]
  rfl

theorem wordEnd_late (h : 2 ≤ e 9) : wWordEnd.run e = e := by
  rw [wWordEnd, run_no (by simp [Expr.eval]; omega), when, run_no (by simp [Expr.eval]; omega)]; rfl

/-- The checks that a newline passes, as facts. -/
structure NLChecks (e : Env) : Prop where
  c0 : e 9 ≠ 5
  c4 : e 9 = 0 → e 8 = 2
  c5 : e 9 = 0 → e 10 ≤ 256
  c6 : e 9 = 0 → e 10 ≠ 0
  c7 : e 9 = 0 → e 11 ≤ 62
  c8 : e 9 = 0 → e 11 ≠ 0
  c9 : e 9 = 0 → e 2 ≤ 255
  c10 : e 9 = 1 → e 8 = 1
  c11 : e 9 = 1 → e 1 = e 11
  c12 : 2 ≤ e 9 → e 1 = e 10
  c14 : e 9 = 2 → e 3 = 0
  c15 : e 9 = 2 → e 5 ≤ 2 * e 12 + 1
  c16 : e 9 = 3 → e 3 = 0
  c17 : e 9 = 3 → e 6 ≠ 0
  c18 : e 9 = 4 → e 3 = 0

theorem nl_checks (hb : e 0 = 10) (pass : ∀ k ∈ wCheckList, ∃ c ∈ k, c.eval e = 0) : NLChecks e := by
  have c0 := wpass_at pass 0 (by decide)
  have c4 := wpass_at pass 4 (by decide)
  have c5 := wpass_at pass 5 (by decide)
  have c6 := wpass_at pass 6 (by decide)
  have c7 := wpass_at pass 7 (by decide)
  have c8 := wpass_at pass 8 (by decide)
  have c9 := wpass_at pass 9 (by decide)
  have c10 := wpass_at pass 10 (by decide)
  have c11 := wpass_at pass 11 (by decide)
  have c12 := wpass_at pass 12 (by decide)
  have c14 := wpass_at pass 14 (by decide)
  have c15 := wpass_at pass 15 (by decide)
  have c16 := wpass_at pass 16 (by decide)
  have c17 := wpass_at pass 17 (by decide)
  have c18 := wpass_at pass 18 (by decide)
  simp only [wCheckList, List.getElem_cons_succ, List.getElem_cons_zero] at c0 c4 c5 c6 c7 c8 c9 c10 c11 c12 c14 c15 c16 c17 c18
  simp [isSP, endw, isNL, hb, Expr.eval] at c0 c4 c5 c6 c7 c8 c9 c10 c11 c12 c14 c15 c16 c17 c18
  exact ⟨c0, fun h => by omega, fun h => by omega, fun h => by omega, fun h => by omega, fun h => by omega,
    fun h => by omega, fun h => by omega, fun h => by omega, fun h => by omega, fun h => by omega, fun h => by omega,
    fun h => by omega, fun h => by omega, fun h => by omega⟩

theorem min_exact {x y B : Nat} (h : x = min y B) (s : x ≤ 256) (big : 257 ≤ B) : x = y := by omega

theorem nl_phase0 {word : Word} {done line} (hb : e 0 = 10) (w : WordOKW e done word) (r : RestW e done line)
    (c : NLChecks e) (p : e 9 = 0) :
    WordOKW (wOnByte.run e) (done ++ [line ++ [word]]) [] ∧ RestW (wOnByte.run e) (done ++ [line ++ [word]]) [] := by
  rw [newline_run hb]
  have h8 := c.c4 p
  have we : wWordEnd.run e = e.set 12 (e 2) := by
    rw [wWordEnd, run_yes (by simp [p, Expr.eval]), run_no (by simp [h8, Expr.eval]), run_no (by simp [h8, Expr.eval])]; rfl
  have le : wLineEnd.run (e.set 12 (e 2)) = (e.set 12 (e 2)).set 9 1 := by
    rw [wLineEnd, run_yes (by simp [Env.set, p, Expr.eval])]; rfl
  rw [we, le]
  obtain ⟨r1, r2, r3, r4, r5, r6, r7, r8, r9, r10, r11⟩ := r
  have ⟨nil, l2, z13, h10, h11⟩ := r4 p
  have ⟨z14, zc⟩ := r3 (by wo)
  subst nil
  have len : line.length = 2 := by simp only [long] at r1; wo
  have X : ∀ k, 9 ≤ k → (((e.set 12 (e 2)).set 9 1).set 8 0) k = if k = 9 then 1 else if k = 12 then e 2 else e k :=
    fun k hk => by simp only [Env.set]; rw [if_neg (by wo)]
  have x8 : (((e.set 12 (e 2)).set 9 1).set 8 0) 8 = 0 := set_at
  generalize ((e.set 12 (e 2)).set 9 1).set 8 0 = Y at X x8
  have ⟨tx, tz⟩ := tabW_same (E := Y) (e := e) fun j h1 h2 => by rw [X j (by wo)]; rw [if_neg (by wo), if_neg (by wo)]
  have y9 : Y 9 = 1 := by rw [X 9 (by wo)]; rfl
  refine ⟨wordOKW_reset _ _ fun h => absurd (y9 ▸ h) (by decide), restW_reset ?_⟩
  obtain ⟨w1, w2, w3, w4, w5, w6, wlen, wp, wq, wc, wlast⟩ := w
  have e10 := c.c5 p
  have e10' := c.c6 p
  have e11 := c.c7 p
  have e11' := c.c8 p
  have e12 := c.c9 p
  have sb := small_big
  have d10 : e 10 = decimal (line.getD 0 []) := min_exact (h10 (by wo)) e10 sb
  have d11 : e 11 = decimal (line.getD 1 []) := min_exact (h11 (by wo)) (by wo) sb
  have d12 : e 2 = decimal word := min_exact w2 (by wo) sb
  have cell0 : ∀ j, j < 2 → cell [line ++ [word]] 0 j = line.getD j [] := fun j hj => by
    simp [cell, List.getD_eq_getElem?_getD, List.getElem?_append_left (show j < line.length by wo)]
  have cell2 : cell [line ++ [word]] 0 2 = word := by
    simp only [cell, List.getD_cons_zero]; rw [← len, line_snoc_end]
  unfold RestW HeadW TabsW
  simp only [List.nil_append]
  rw [tx, x8, y9, X 10 (by wo), X 11 (by wo), X 12 (by wo), X 13 (by wo), X 14 (by wo)]
  simp only [show (10 : Nat) ≠ 9 by decide, show (10 : Nat) ≠ 12 by decide, show (11 : Nat) ≠ 9 by decide,
    show (11 : Nat) ≠ 12 by decide, show (13 : Nat) ≠ 9 by decide, show (13 : Nat) ≠ 12 by decide,
    show (14 : Nat) ≠ 9 by decide, show (14 : Nat) ≠ 12 by decide, if_false, if_true, show (12 : Nat) ≠ 9 by decide]
  refine ⟨by simp, by decide, fun _ => ⟨z14, fun i hi => ?_⟩, fun h => absurd h (by decide),
    fun _ => ⟨⟨by simp, by rw [cell0 0 (by decide)]; exact d10, by rw [cell0 1 (by decide)]; exact d11,
      by rw [cell2]; exact d12, by wo, e10, by wo, e11, by wo⟩, by wo, fun i hi => absurd hi (by wo)⟩,
    fun _ => ⟨by simp, by simp [z13], by wo, fun h => absurd h (by simp)⟩,
    fun h => absurd h (by decide), fun h => absurd h (by decide), fun h => absurd h (by decide),
    fun h => absurd h (by decide), fun h => absurd h (by decide)⟩
  rw [X _ (by simp only [WCX]; wo), X _ (by simp only [WCZ]; wo), if_neg (by simp only [WCX]; wo),
    if_neg (by simp only [WCX]; wo), if_neg (by simp only [WCZ]; wo), if_neg (by simp only [WCZ]; wo)]
  exact zc i hi

theorem nl_phase1 {word : Word} {done line} (hb : e 0 = 10) (w : WordOKW e done word) (r : RestW e done line)
    (c : NLChecks e) (p : e 9 = 1) :
    WordOKW (wOnByte.run e) (done ++ [line ++ [word]]) [] ∧ RestW (wOnByte.run e) (done ++ [line ++ [word]]) [] := by
  rw [newline_run hb]
  obtain ⟨r1, r2, r3, r4, r5, r6, r7, r8, r9, r10, r11⟩ := r
  have h8 := c.c10 p
  have ⟨hd, h13, tabs⟩ := r5 (by wo)
  have ⟨l1, dlen, lt13, first⟩ := r6 p
  have ⟨z14, zc⟩ := r3 (by wo)
  have n256 := hd.2.2.2.2.2.1
  have m62 := hd.2.2.2.2.2.2.2.1
  have m1 := hd.2.2.2.2.2.2.1
  have c13 : e 13 < 256 := by wo
  have we : wWordEnd.run e = e.set (WZ + e 13) (e 4) := by
    rw [wWordEnd, run_no (by simp [p, Expr.eval]), when, run_yes (by simp [p, Expr.eval]),
      run_no (by simp [h8, Expr.eval])]
    show e.set (WZ + min (e 13) 255) (e 4) = _
    rw [Nat.min_eq_left (by wo)]
  rw [we]
  generalize hY : e.set (WZ + e 13) (e 4) = Y
  have y : ∀ k, k ≠ WZ + e 13 → Y k = e k := fun k hk => by rw [← hY]; exact set_out hk
  have yz : Y (WZ + e 13) = e 4 := by rw [← hY]; exact set_at
  have le : wLineEnd.run Y = if e 13 + 1 = e 10 then (Y.set 13 (e 13 + 1)).set 9 2 else Y.set 13 (e 13 + 1) := by
    have y9 : Y 9 = 1 := by rw [y 9 (by simp only [WZ]; wo), p]
    have y13 : Y 13 = e 13 := y 13 (by simp only [WZ]; wo)
    have y10 : Y 10 = e 10 := y 10 (by simp only [WZ]; wo)
    rw [wLineEnd, run_no (by simp [y9, Expr.eval]), run_yes (by simp [y9, Expr.eval])]
    simp only [Stmt.run, Expr.eval, eval_V, y13, when]
    rw [Nat.min_eq_left (show e 13 + 1 ≤ long by simp only [long]; wo)]
    by_cases last : e 13 + 1 = e 10
    · rw [if_pos last, if_neg (by simp [Env.set, y10, last, Expr.eval])]
    · rw [if_neg last, if_pos (by simp [Env.set, y10, Expr.eval]; wo)]
  rw [le]
  have one : line.length = 1 := by simp only [long] at r1; wo
  obtain ⟨w1, w2, w3, w4, w5, w6, wlen, wp, wq, wc, wlast⟩ := w
  have mlen : word.length = e 11 := by have k := c.c11 p; simp only [long] at w1; wo
  have bin : e 4 = binary word := by rw [w3, Nat.min_eq_left (binary_small word (by wo))]
  have ⟨f0, f1⟩ := first (by wo)
  have l0 : line = [line.getD 0 []] := by
    match line, one with
    | [a], _ => rfl
  -- The new line of qubit `e 13`.
  have cnew : ∀ j, cell (done ++ [line ++ [word]]) (e 13 + 1) j = if j = 0 then line.getD 0 [] else if j = 1 then word else [] := by
    intro j
    rw [← dlen, cell_last, l0]
    rcases (show j = 0 ∨ j = 1 ∨ 2 ≤ j by wo) with h | h | h
    · subst h; simp
    · subst h; simp
    · rw [if_neg (by wo), if_neg (by wo)]
      obtain ⟨k, rfl⟩ : ∃ k, j = k + 2 := ⟨j - 2, by wo⟩
      simp
  have cold : ∀ k j, k ≤ e 13 → cell (done ++ [line ++ [word]]) k j = cell done k j := fun k j hk =>
    cell_snoc (by wo)
  have tz : ∀ i, tabZW Y i = if i = e 13 then e 4 else tabZW e i := by
    intro i; simp only [tabZW]
    by_cases hi : i = e 13
    · subst hi; rw [if_pos c13, if_pos rfl, yz]
    · rw [if_neg hi]; split <;> (try rfl); exact y _ (by wo)
  have tx : tabXW Y = tabXW e := funext fun i => by
    simp only [tabXW]; split <;> (try rfl); exact y _ (by simp only [WX, WZ]; wo)
  constructor
  · apply wordOKW_reset
    intro h
    by_cases last : e 13 + 1 = e 10
    · rw [if_pos last] at h ⊢; simp [Env.set] at h
    · rw [if_neg last] at h ⊢; simp [Env.set, y 9 (by simp only [WZ]; wo), p] at h
  apply restW_reset
  generalize hX : (if e 13 + 1 = e 10 then (Y.set 13 (e 13 + 1)).set 9 2 else Y.set 13 (e 13 + 1)).set 8 0 = X
  have x8 : X 8 = 0 := by rw [← hX]; exact set_at
  have x13 : X 13 = e 13 + 1 := by rw [← hX]; split <;> simp [Env.set]
  have x9 : X 9 = if e 13 + 1 = e 10 then 2 else 1 := by
    rw [← hX]; split <;> simp [Env.set, y 9 (by simp only [WZ]; wo), p]
  have xk : ∀ k, k ≠ 8 → k ≠ 9 → k ≠ 13 → X k = Y k := fun k a b d => by
    rw [← hX]; split <;> simp [Env.set, a, b, d]
  have xe : ∀ k, k ≠ 8 → k ≠ 9 → k ≠ 13 → k ≠ WZ + e 13 → X k = e k := fun k a b d f => by rw [xk k a b d, y k f]
  have tx' : tabXW X = tabXW e := by
    rw [← tx]; funext i; simp only [tabXW]; split <;> (try rfl); exact xk _ (by simp only [WX]; wo) (by simp only [WX]; wo) (by simp only [WX]; wo)
  have tz' : tabZW X = tabZW Y := by
    funext i; simp only [tabZW]; split <;> (try rfl); exact xk _ (by simp only [WZ]; wo) (by simp only [WZ]; wo) (by simp only [WZ]; wo)
  unfold RestW HeadW TabsW
  rw [tx', tz', x8, x9, x13, xe 10 (by decide) (by decide) (by decide) (by simp only [WZ]; wo),
    xe 11 (by decide) (by decide) (by decide) (by simp only [WZ]; wo), xe 12 (by decide) (by decide) (by decide) (by simp only [WZ]; wo),
    xe 14 (by decide) (by decide) (by decide) (by simp only [WZ]; wo)]
  have head : HeadW e (done ++ [line ++ [word]]) := by
    unfold HeadW
    rw [cold 0 0 (by wo), cold 0 1 (by wo), cold 0 2 (by wo)]
    exact ⟨by simp, hd.2⟩
  have tabs : TabsW e (done ++ [line ++ [word]]) (e 13) := fun i hi => by
    rw [cold _ _ (by wo), cold _ _ (by wo)]; exact (r5 (by wo)).2.2 i hi
  have newtab : ∀ i, i < e 13 + 1 → (tabXW e i = binary (cell (done ++ [line ++ [word]]) (i + 1) 0) ∧
      (if i = e 13 then e 4 else tabZW e i) = binary (cell (done ++ [line ++ [word]]) (i + 1) 1) ∧
      (cell (done ++ [line ++ [word]]) (i + 1) 0).length = e 11 ∧ (cell (done ++ [line ++ [word]]) (i + 1) 1).length = e 11) := by
    intro i hi
    by_cases at13 : i = e 13
    · subst at13
      rw [cnew, cnew, if_pos rfl, if_pos rfl, if_neg (by decide), if_pos rfl]
      exact ⟨f0, bin, f1, mlen⟩
    · rw [if_neg at13]; exact tabs i (by wo)
  have cxs : ∀ i, i < 256 → X (WCX + i) = 0 ∧ X (WCZ + i) = 0 := fun i hi => by
    rw [xe _ (by simp only [WCX]; wo) (by simp only [WCX]; wo) (by simp only [WCX]; wo) (by simp only [WCX, WZ]; wo),
      xe _ (by simp only [WCZ]; wo) (by simp only [WCZ]; wo) (by simp only [WCZ]; wo) (by simp only [WCZ, WZ]; wo)]
    exact zc i hi
  by_cases last : e 13 + 1 = e 10
  · simp only [if_pos last]
    refine ⟨by simp, by decide, fun _ => ⟨z14, cxs⟩, fun h => absurd h (by decide), fun _ => ⟨head, by wo, fun i hi => ?_⟩,
      fun h => absurd h (by decide), fun _ => ⟨by simp, last, ?_⟩, fun h => absurd h (by decide), fun h => absurd h (by decide),
      fun h => absurd h (by decide), fun h => absurd h (by decide)⟩
    · rw [tz]; exact newtab i hi
    · simp; wo
  · simp only [if_neg last]
    refine ⟨by simp, by decide, fun _ => ⟨z14, cxs⟩, fun h => absurd h (by decide), fun _ => ⟨head, by wo, fun i hi => ?_⟩,
      fun _ => ⟨by simp, by simp; wo, by wo, fun h => absurd h (by simp)⟩, fun h => absurd h (by decide),
      fun h => absurd h (by decide), fun h => absurd h (by decide), fun h => absurd h (by decide), fun h => absurd h (by decide)⟩
    rw [tz]; exact newtab i hi

/-- After P, Q and the rows, the variables that the line sets, and the meaning kept for the lines before. -/
theorem late_line {word : Word} {done line} {X : Env} (r : RestW e done line) (h2 : 2 ≤ e 9)
    (x8 : X 8 = 0) (xk : ∀ k, k ≠ 8 → k ≠ 9 → k ≠ 14 → X k = e k) :
    HeadW X (done ++ [line ++ [word]]) ∧ X 13 = X 10 ∧ TabsW X (done ++ [line ++ [word]]) (X 13) ∧ line = [] ∧
      tabXW X = tabXW e ∧ tabZW X = tabZW e ∧
      (∀ k, k < done.length → cell (done ++ [line ++ [word]]) k 0 = cell done k 0) ∧
      cell (done ++ [line ++ [word]]) done.length 0 = word := by
  obtain ⟨r1, r2, r3, r4, r5, r6, r7, r8, r9, r10, r11⟩ := r
  have ⟨hd, h13, tabs⟩ := r5 (by wo)
  have ⟨nil, e13, dlen⟩ := r7 h2
  subst nil
  have ⟨tx, tz⟩ := tabW_same (E := X) (e := e) fun j a b => xk j (by wo) (by wo) (by wo)
  have x10 := xk 10 (by decide) (by decide) (by decide)
  have x11 := xk 11 (by decide) (by decide) (by decide)
  have x12 := xk 12 (by decide) (by decide) (by decide)
  have x13 := xk 13 (by decide) (by decide) (by decide)
  have cold : ∀ k j, k < done.length → cell (done ++ [[] ++ [word]]) k j = cell done k j := fun k j hk => cell_snoc hk
  refine ⟨?_, by rw [x13, x10, e13], fun i hi => ?_, rfl, tx, tz, fun k hk => cold k 0 hk, by rw [cell_last]; rfl⟩
  · unfold HeadW
    rw [x10, x11, x12, cold 0 0 (by wo), cold 0 1 (by wo), cold 0 2 (by wo)]
    exact ⟨by simp, hd.2⟩
  · rw [x13] at hi
    rw [tx, tz, x11, cold _ _ (by wo), cold _ _ (by wo)]
    exact tabs i hi

theorem plineW_keep {done : List (List Word)} {X : Env} {l : List Word} (hp : PLineW e done)
    (len : e 10 + 1 < done.length) (x10 : X 10 = e 10) (x12 : X 12 = e 12) (tx : tabXW X = tabXW e) (tz : tabZW X = tabZW e)
    (px : ∀ j, WPX ≤ j → j < WCX → X j = e j) (n256 : e 10 ≤ 256) : PLineW X (done ++ [l]) := by
  unfold PLineW at *
  rw [x10, x12, tx, tz, cell_snoc len]
  obtain ⟨a, b, c, d⟩ := hp
  refine ⟨a, b, c, fun i hi => ?_⟩
  rw [px _ (by simp only [WPX]; omega) (by simp only [WPX, WCX]; omega), px _ (by simp only [WPZ, WPX]; omega)
    (by simp only [WPZ, WCX]; omega)]
  exact d i hi

theorem qlineW_keep {done : List (List Word)} {X : Env} {l : List Word} (hq : QLineW e done)
    (len : e 10 + 2 < done.length) (x10 : X 10 = e 10) (tx : tabXW X = tabXW e) (tz : tabZW X = tabZW e) :
    QLineW X (done ++ [l]) := by
  unfold QLineW at *
  rw [x10, tx, tz, cell_snoc len, cell_snoc (by omega)]
  exact hq

theorem nl_phase2 {word : Word} {done line} (hb : e 0 = 10) (w : WordOKW e done word) (r : RestW e done line)
    (c : NLChecks e) (p : e 9 = 2) :
    WordOKW (wOnByte.run e) (done ++ [line ++ [word]]) [] ∧ RestW (wOnByte.run e) (done ++ [line ++ [word]]) [] := by
  rw [newline_run hb, wordEnd_late (by omega)]
  have le : wLineEnd.run e = e.set 9 3 := by
    rw [wLineEnd, run_no (by simp [p, Expr.eval]), run_no (by simp [p, Expr.eval]), run_yes (by simp [p, Expr.eval])]; rfl
  rw [le]
  generalize hX : (e.set 9 3).set 8 0 = X
  have x8 : X 8 = 0 := by rw [← hX]; exact set_at
  have x9 : X 9 = 3 := by rw [← hX]; simp [Env.set]
  have xk : ∀ k, k ≠ 8 → k ≠ 9 → k ≠ 14 → X k = e k := fun k a b _ => by rw [← hX]; simp [Env.set, a, b]
  have ⟨head, x13, tabs, nil, tx, tz, cold, cnew⟩ := late_line (word := word) r (by omega) x8 xk
  subst nil
  obtain ⟨r1, r2, r3, r4, r5, r6, r7, r8, r9, r10, r11⟩ := r
  obtain ⟨w1, w2, w3, w4, w5, w6, wlen, wp, wq, wc, wlast⟩ := w
  have ⟨z14, zc⟩ := r3 (by wo)
  have ⟨_, e13, dlen⟩ := r7 (by wo)
  have n256 := (r5 (by wo)).1.2.2.2.2.2.1
  have x10 := xk 10 (by decide) (by decide) (by decide)
  have x12 := xk 12 (by decide) (by decide) (by decide)
  have x14 : X 14 = e 14 := by rw [← hX]; simp [Env.set]
  have mlen : word.length = e 10 := by have k := c.c12 (by wo); simp only [long] at w1; wo
  refine ⟨wordOKW_reset _ _ fun h => absurd (x9 ▸ h) (by decide), restW_reset ?_⟩
  unfold RestW
  rw [x8, x9, x14, x13]
  have dl : done.length = e 10 + 1 := by rw [dlen, p, z14]; simp
  refine ⟨by simp, by decide, fun _ => ⟨z14, fun i hi => ?_⟩, fun h => absurd h (by decide), fun _ => ⟨head, by wo, x13 ▸ tabs⟩,
    fun h => absurd h (by decide), fun _ => ⟨by simp, by simp, by simp [x10]; wo⟩, fun _ => ?_, fun h => absurd h (by decide),
    fun h => absurd h (by decide), fun h => absurd h (by decide)⟩
  · rw [xk _ (by simp only [WCX]; wo) (by simp only [WCX]; wo) (by simp only [WCX]; wo),
      xk _ (by simp only [WCZ]; wo) (by simp only [WCZ]; wo) (by simp only [WCZ]; wo)]
    exact zc i hi
  · unfold PLineW
    rw [x10, x12, tx, tz, ← dl, cnew, mlen, ← w4, c.c14 p]
    refine ⟨rfl, rfl, ?_, fun i hi => ?_⟩
    · have := c.c15 p; have := (r5 (by wo)).1.2.2.2.2.2.2.2.2; have h5 := w5; simp only [long] at h5; wo
    · rw [xk _ (by simp only [WPX]; wo) (by simp only [WPX]; wo) (by simp only [WPX]; wo),
        xk _ (by simp only [WPZ]; wo) (by simp only [WPZ]; wo) (by simp only [WPZ]; wo)]
      exact wp p i (by wo)

theorem nl_phase3 {word : Word} {done line} (hb : e 0 = 10) (w : WordOKW e done word) (r : RestW e done line)
    (c : NLChecks e) (p : e 9 = 3) (b6 : e 6 ≤ 1) :
    WordOKW (wOnByte.run e) (done ++ [line ++ [word]]) [] ∧ RestW (wOnByte.run e) (done ++ [line ++ [word]]) [] := by
  rw [newline_run hb, wordEnd_late (by omega)]
  have le : wLineEnd.run e = e.set 9 4 := by
    rw [wLineEnd, run_no (by simp [p, Expr.eval]), run_no (by simp [p, Expr.eval]), run_no (by simp [p, Expr.eval]),
      run_yes (by simp [p, Expr.eval])]; rfl
  rw [le]
  generalize hX : (e.set 9 4).set 8 0 = X
  have x8 : X 8 = 0 := by rw [← hX]; exact set_at
  have x9 : X 9 = 4 := by rw [← hX]; simp [Env.set]
  have xk : ∀ k, k ≠ 8 → k ≠ 9 → k ≠ 14 → X k = e k := fun k a b _ => by rw [← hX]; simp [Env.set, a, b]
  have ⟨head, x13, tabs, nil, tx, tz, cold, cnew⟩ := late_line (word := word) r (by omega) x8 xk
  subst nil
  obtain ⟨r1, r2, r3, r4, r5, r6, r7, r8, r9, r10, r11⟩ := r
  obtain ⟨w1, w2, w3, w4, w5, w6, wlen, wp, wq, wc, wlast⟩ := w
  have ⟨z14, zc⟩ := r3 (by wo)
  have ⟨_, e13, dlen⟩ := r7 (by wo)
  have hd := (r5 (by wo)).1
  have n256 := hd.2.2.2.2.2.1
  have x10 := xk 10 (by decide) (by decide) (by decide)
  have x11 := xk 11 (by decide) (by decide) (by decide)
  have x12 := xk 12 (by decide) (by decide) (by decide)
  have x14 : X 14 = e 14 := by rw [← hX]; simp [Env.set]
  have mlen : word.length = e 10 := by have k := c.c12 (by wo); simp only [long] at w1; wo
  have dl : done.length = e 10 + 2 := by rw [dlen, p, z14]; simp
  have cx : ∀ i, i < 256 → X (WCX + i) = 0 ∧ X (WCZ + i) = 0 := fun i hi => by
    rw [xk _ (by simp only [WCX]; wo) (by simp only [WCX]; wo) (by simp only [WCX]; wo),
      xk _ (by simp only [WCZ]; wo) (by simp only [WCZ]; wo) (by simp only [WCZ]; wo)]
    exact zc i hi
  refine ⟨wordOKW_reset _ _ fun _ i hi => ?_, restW_reset ?_⟩
  · rw [(cx i (by rw [x10] at hi; wo)).1, (cx i (by rw [x10] at hi; wo)).2, x14, z14]
    simp [rowsDone, colW, binary]
  unfold RestW
  rw [x8, x9, x14, x13, z14]
  refine ⟨by simp, by decide, fun h => absurd h (by decide), fun h => absurd h (by decide), fun _ => ⟨head, by wo, x13 ▸ tabs⟩,
    fun h => absurd h (by decide), fun _ => ⟨by simp, by simp, by simp [x10]; wo⟩,
    fun _ => plineW_keep (r8 (by wo)) (by wo) x10 x12 tx tz
      (fun j a d => xk j (by simp only [WPX] at a; wo) (by simp only [WPX] at a; wo) (by simp only [WPX] at a; wo)) n256,
    fun _ => ⟨?_, fun s hs => absurd hs (Nat.not_lt_zero _)⟩,
    fun _ => by rw [x11]; have := hd.2.2.2.2.2.2.1; wo, fun h => absurd h (by decide)⟩
  unfold QLineW
  rw [x10, tx, tz, ← dl, cnew, cold _ (by wo), mlen, ← w4, c.c16 p, ← wq p]
  refine ⟨rfl, rfl, ?_⟩
  have := c.c17 p
  wo

theorem nl_phase4 {word : Word} {done line} (hb : e 0 = 10) (w : WordOKW e done word) (r : RestW e done line)
    (c : NLChecks e) (p : e 9 = 4) :
    WordOKW (wOnByte.run e) (done ++ [line ++ [word]]) [] ∧ RestW (wOnByte.run e) (done ++ [line ++ [word]]) [] := by
  rw [newline_run hb, wordEnd_late (by omega)]
  obtain ⟨r1, r2, r3, r4, r5, r6, r7, r8, r9, r10, r11⟩ := r
  have lt14 := r10 p
  have hd := (r5 (by wo)).1
  have m62 := hd.2.2.2.2.2.2.2.1
  have le : wLineEnd.run e = if e 14 + 1 = e 11 then (e.set 14 (e 14 + 1)).set 9 5 else e.set 14 (e 14 + 1) := by
    rw [wLineEnd, run_no (by simp [p, Expr.eval]), run_no (by simp [p, Expr.eval]), run_no (by simp [p, Expr.eval]),
      run_no (by simp [p, Expr.eval]), when, run_yes (by simp [p, Expr.eval])]
    simp only [Stmt.run, Expr.eval, eval_V, when]
    rw [Nat.min_eq_left (show e 14 + 1 ≤ long by simp only [long]; wo)]
    by_cases last : e 14 + 1 = e 11
    · rw [if_pos last, if_neg (by simp [Env.set, last, Expr.eval])]
    · rw [if_neg last, if_pos (by simp [Env.set, Expr.eval]; wo)]
  rw [le]
  generalize hX : (if e 14 + 1 = e 11 then (e.set 14 (e 14 + 1)).set 9 5 else e.set 14 (e 14 + 1)).set 8 0 = X
  have x8 : X 8 = 0 := by rw [← hX]; exact set_at
  have x9 : X 9 = if e 14 + 1 = e 11 then 5 else 4 := by rw [← hX]; split <;> simp [Env.set, p]
  have x14 : X 14 = e 14 + 1 := by rw [← hX]; split <;> simp [Env.set]
  have xk : ∀ k, k ≠ 8 → k ≠ 9 → k ≠ 14 → X k = e k := fun k a b d => by rw [← hX]; split <;> simp [Env.set, a, b, d]
  have ⟨head, x13, tabs, nil, tx, tz, cold, cnew⟩ := late_line (word := word) ⟨r1, r2, r3, r4, r5, r6, r7, r8, r9, r10, r11⟩
    (by omega) x8 xk
  subst nil
  obtain ⟨w1, w2, w3, w4, w5, w6, wlen, wp, wq, wc, wlast⟩ := w
  have ⟨_, e13, dlen⟩ := r7 (by wo)
  have n256 := hd.2.2.2.2.2.1
  have x10 := xk 10 (by decide) (by decide) (by decide)
  have x11 := xk 11 (by decide) (by decide) (by decide)
  have x12 := xk 12 (by decide) (by decide) (by decide)
  have mlen : word.length = e 10 := by have k := c.c12 (by wo); simp only [long] at w1; wo
  have dl : done.length = e 10 + 3 + e 14 := by rw [dlen, p]; simp
  have rows : rowsDone (done ++ [[] ++ [word]]) (e 10) (e 14 + 1) = rowsDone done (e 10) (e 14) ++ [word] :=
    rowsDone_snoc dl
  have ⟨q, rl⟩ := r9 (by wo)
  have rlines : RLinesW X (done ++ [[] ++ [word]]) (e 14 + 1) := by
    intro s hs
    rw [x10, tx, tz]
    by_cases at_end : s = e 14
    · subst at_end
      rw [← dl, cnew, mlen, ← w4, c.c18 p]; exact ⟨rfl, rfl⟩
    · rw [cold _ (by wo)]; exact rl s (by wo)
  have cols : ∀ i, i < e 10 → binary (colNow xishB (rowsDone done (e 10) (e 14)) word i) =
      binary (colW xishB (rowsDone (done ++ [[] ++ [word]]) (e 10) (e 14 + 1)) i) ∧
      binary (colNow zishB (rowsDone done (e 10) (e 14)) word i) =
      binary (colW zishB (rowsDone (done ++ [[] ++ [word]]) (e 10) (e 14 + 1)) i) := fun i hi => by
    rw [rows, colNow_full _ _ _ _ (by wo), colNow_full _ _ _ _ (by wo)]; exact ⟨rfl, rfl⟩
  refine ⟨wordOKW_reset _ _ fun h i hi => ?_, restW_reset ?_⟩
  · rw [x10] at hi ⊢
    rw [x14, xk _ (by simp only [WCX]; wo) (by simp only [WCX]; wo) (by simp only [WCX]; wo),
      xk _ (by simp only [WCZ]; wo) (by simp only [WCZ]; wo) (by simp only [WCZ]; wo), (wc p i hi).1, (wc p i hi).2]
    exact cols i hi
  unfold RestW
  rw [x8, x9, x14, x13]
  have common := fun (h : 1 ≤ (if e 14 + 1 = e 11 then 5 else 4 : Nat)) => (⟨head, by wo, x13 ▸ tabs⟩ :
    HeadW X (done ++ [[] ++ [word]]) ∧ X 10 ≤ X 10 ∧ TabsW X (done ++ [[] ++ [word]]) (X 10))
  have pl : PLineW X (done ++ [[] ++ [word]]) := plineW_keep (r8 (by wo)) (by wo) x10 x12 tx tz
    (fun j a d => xk j (by simp only [WPX] at a; wo) (by simp only [WPX] at a; wo) (by simp only [WPX] at a; wo)) n256
  have ql : QLineW X (done ++ [[] ++ [word]]) := qlineW_keep q (by wo) x10 tx tz
  by_cases last : e 14 + 1 = e 11
  · simp only [if_pos last]
    refine ⟨by simp, by decide, fun h => absurd h (by decide), fun h => absurd h (by decide), fun _ => common (by simp [last]),
      fun h => absurd h (by decide), fun _ => ⟨by simp, by simp, by simp [x10, dl]; wo⟩, fun _ => pl, fun _ => ⟨ql, rlines⟩,
      fun h => absurd h (by decide), fun _ => ⟨by rw [x11, last], fun i hi => ?_⟩⟩
    rw [x10] at hi ⊢
    rw [tx, tz, ← (cols i hi).1, ← (cols i hi).2]
    exact wlast p last i (by wo)
  · simp only [if_neg last]
    refine ⟨by simp, by decide, fun h => absurd h (by decide), fun h => absurd h (by decide), fun _ => common (by simp [last]),
      fun h => absurd h (by decide), fun _ => ⟨by simp, by simp, by simp [x10, dl]; wo⟩, fun _ => pl, fun _ => ⟨ql, rlines⟩,
      fun _ => by rw [x11]; wo, fun h => absurd h (by decide)⟩

theorem newline_okW {word : Word} {done line} (hb : e 0 = 10) (w : WordOKW e done word) (r : RestW e done line)
    (pass : ∀ k ∈ wCheckList, ∃ c ∈ k, c.eval e = 0) (b6 : e 6 ≤ 1) :
    WordOKW (wOnByte.run e) (done ++ [line ++ [word]]) [] ∧ RestW (wOnByte.run e) (done ++ [line ++ [word]]) [] := by
  have c := nl_checks hb pass
  have r2 := r.2.1
  have : e 9 = 0 ∨ e 9 = 1 ∨ e 9 = 2 ∨ e 9 = 3 ∨ e 9 = 4 := by have := c.c0; omega
  rcases this with p | p | p | p | p
  · exact nl_phase0 hb w r c p
  · exact nl_phase1 hb w r c p
  · exact nl_phase2 hb w r c p
  · exact nl_phase3 hb w r c p b6
  · exact nl_phase4 hb w r c p

/-! ## Every byte -/

theorem wOnByte_keeps : wOnByte.keeps 7 = true := by decide +kernel

theorem witness_vars_length : witness.vars.length = 1552 := by
  show (witnessHead ++ List.replicate 512 (0, top) ++ List.replicate 512 (0, 1) ++ List.replicate 512 (0, top)).length = 1552
  simp only [List.length_append, List.length_replicate]; rfl

theorem step_invW {env : Env} {s : Split} (h : InvW env s) (b : Byte) : InvW (witness.onByte env b) (s.read b) := by
  have ch := Machine.checked witness_ok
  have wb := ch.withByte h.1 b
  refine ⟨Stmt.within ch.step wb, ?_⟩
  replace h := h.2
  have run : witness.onByte env b = wOnByte.run ((allChecks wCheckList).run (env.set 0 b.toNat)) := rfl
  rw [run]
  have ⟨a, _, c⟩ := allChecks_run wCheckList (env.set 0 b.toNat)
  have e0 : ∀ j, 1 ≤ j → (env.set 0 b.toNat) j = env j := fun j hj => by simp [Env.set]; omega
  have k7 := Stmt.run_keeps (env := (allChecks wCheckList).run (env.set 0 b.toNat)) wOnByte_keeps
  refine ⟨?_, fun one => ?_⟩
  · rw [k7]; rcases a with a | a <;> rw [a]
    · rw [e0 7 (by omega)]; exact h.1
    · omega
  · rw [k7] at one
    have ⟨o7, same, pass⟩ := c one
    have b6 : (env.set 0 b.toNat) 6 ≤ 1 := by
      have := wb 6 (by rw [witness_vars_length]; decide)
      rw [witness_most_eq] at this
      exact this
    rw [same]
    have ⟨w, r⟩ := h.2 (by rw [← e0 7 (by omega)]; exact o7)
    -- The byte is in variable 0, which neither part reads.
    have w' : WordOKW (env.set 0 b.toNat) s.done s.word := by
      have ⟨tx, tz⟩ := tabW_same (E := env.set 0 b.toNat) (e := env) fun j a _ => e0 j (by omega)
      unfold WordOKW at *
      rw [tx, tz]
      simp (disch := (simp only [WPX, WPZ, WCX, WCZ]; omega)) only [set_out]
      exact w
    have r' : RestW (env.set 0 b.toNat) s.done s.line :=
      RestW.transfer (fun j a _ => e0 j (by omega)) (fun _ j a _ => e0 j (by omega)) (fun _ j a _ => e0 j (by omega)) r
    have hb : (env.set 0 b.toNat) 0 = b.toNat := by simp [Env.set]
    have small : b.toNat < 256 := b.isLt
    by_cases nl : b.toNat = 10
    · have : s.read b = ⟨s.done ++ [s.line ++ [s.word]], [], []⟩ := by
        simp [Split.read, (bv_eq (show 10 < 256 by omega)).2 nl]
      rw [this]
      exact newline_okW (hb.trans nl) w' r' pass b6
    · by_cases sp : b.toNat = 32
      · have : s.read b = ⟨s.done, s.line ++ [s.word], []⟩ := by
          have : ¬ b = 10#8 := fun q => nl ((bv_eq (show 10 < 256 by omega)).1 q)
          simp [Split.read, this, (bv_eq (show 32 < 256 by omega)).2 sp]
        rw [this]
        exact space_okW (hb.trans sp) w' r' pass
      · have : s.read b = ⟨s.done, s.line, s.word ++ [b]⟩ := by
          have h10 : ¬ b = 10#8 := fun q => nl ((bv_eq (show 10 < 256 by omega)).1 q)
          have h32 : ¬ b = 32#8 := fun q => sp ((bv_eq (show 32 < 256 by omega)).1 q)
          simp [Split.read, h10, h32]
        rw [this]
        exact letter_okW hb nl sp w' r' pass

theorem inv_foldW : ∀ (input : List Byte) (env : Env) (s : Split), InvW env s →
    InvW (input.foldl witness.onByte env) (input.foldl Split.read s)
  | [], _, _, h => h
  | b :: rest, env, s, h => inv_foldW rest _ _ (step_invW h b)

theorem inv_startW : InvW witness.start Split.start := by
  have st : ∀ i, witness.start i = (witnessVars.getD i (0, 0)).1 := fun _ => rfl
  have tail : ∀ i, 16 ≤ i → witness.start i = 0 := fun i hi => by
    rw [st, witnessVars, List.getD_eq_getElem?_getD]
    simp only [List.getElem?_append, List.length_append, List.length_replicate, List.getElem?_replicate,
      show witnessHead.length = 16 from rfl]
    repeat' split
    all_goals first | rfl | omega
  have v : ∀ i, i < 16 → witness.start i = (witnessHead.getD i (0, 0)).1 := fun i hi => by
    rw [st, witnessVars, List.getD_eq_getElem?_getD, List.getD_eq_getElem?_getD, List.append_assoc, List.append_assoc,
      List.getElem?_append_left (by simp [witnessHead]; omega)]
  refine ⟨(Machine.checked witness_ok).start, by rw [v 7 (by decide)]; decide, fun _ => ⟨?_, ?_⟩⟩
  · have tx : tabXW witness.start = fun _ => 0 := funext fun i => by
      simp only [tabXW]; split <;> (try rfl); exact tail _ (by simp only [WX]; omega)
    have tz : tabZW witness.start = fun _ => 0 := funext fun i => by
      simp only [tabZW]; split <;> (try rfl); exact tail _ (by simp only [WZ]; omega)
    unfold WordOKW
    rw [tx, tz]
    simp only [v 1 (by decide), v 2 (by decide), v 3 (by decide), v 4 (by decide), v 5 (by decide), v 6 (by decide),
      v 9 (by decide), Split.start]
    refine ⟨by decide, by simp [decimal]; decide, by simp [binary]; decide, by simp [wsyn, xorUpTo]; decide,
      by simp [heavy, Pauli.count]; decide, fun _ => by decide, fun h => absurd h (by decide), fun h => absurd h (by decide),
      fun h => absurd h (by decide), fun h => absurd h (by decide), fun h => absurd h (by decide)⟩
  · unfold RestW
    simp only [v 8 (by decide), v 9 (by decide), v 13 (by decide), v 14 (by decide), Split.start]
    refine ⟨by decide, by decide, fun _ => ⟨by decide, fun i hi => ⟨tail _ (by simp only [WCX]; omega),
      tail _ (by simp only [WCZ]; omega)⟩⟩, fun _ => ⟨trivial, by decide, by decide, fun h => absurd h (by decide),
      fun h => absurd h (by decide)⟩, fun h => absurd h (by decide), fun h => absurd h (by decide),
      fun h => absurd h (by decide), fun h => absurd h (by decide), fun h => absurd h (by decide),
      fun h => absurd h (by decide), fun h => absurd h (by decide)⟩

/-! ## The verdict -/

/-- The product of `p` with row `r` of rows read from words is bit `m - 1 - r` of its syndrome as a number. -/
theorem omega_row {n m : Nat} (xw zw : Nat → Word) (len : ∀ i, i < n → (xw i).length = m ∧ (zw i).length = m)
    (p : Pauli n) (r : Nat) (hr : r < m) :
    omega p ⟨fun i => bit (zw i.val) r, fun i => bit (xw i.val) r⟩ =
      (natSyn (fun i => binary (xw i)) (fun i => binary (zw i)) p).testBit (m - 1 - r) := by
  simp only [natSyn, testBit_foldl, Nat.zero_testBit, Nat.testBit_xor, testBit_ite, testBit_binary, omega]
  congr 1
  funext acc i
  rw [(len i.val i.isLt).1, (len i.val i.isLt).2]
  have : m - 1 - (m - 1 - r) = r := by omega
  simp [show m - 1 - r < m by omega, this]

theorem foldl_finB (g : Nat → Bool) : ∀ n,
    (List.finRange n).foldl (fun a (i : Fin n) => a ^^ g i.val) false = (List.range n).foldl (fun a i => a ^^ g i) false
  | 0 => rfl
  | n + 1 => by
    rw [List.finRange_succ_last, List.foldl_append, List.foldl_map, List.range_succ, List.foldl_append]
    simp only [Fin.val_castSucc, Fin.val_last, List.foldl_cons, List.foldl_nil]
    rw [foldl_finB g n]

theorem xorUpTo_nb (g : Nat → Bool) : ∀ k, xorUpTo k (fun i => nb (g i)) = nb ((List.range k).foldl (fun a i => a ^^ g i) false)
  | 0 => rfl
  | k + 1 => by
    rw [xorUpTo_succ, xorUpTo_nb g k, List.range_succ, List.foldl_append]
    simp only [List.foldl_cons, List.foldl_nil]
    cases (List.range k).foldl (fun a i => a ^^ g i) false <;> cases g k <;> rfl

/-- The product that the checker counts is the product of the two Paulis. -/
theorem wOmega_eq {n : Nat} (P Q : Word) (hq : Q.length = n) :
    wOmega P Q = nb (omega (pauliOf n P) (pauliOf n Q)) := by
  unfold wOmega
  have : ∀ i, (nb (xishB (P.getD i 0#8)) * nb (zishB (Q.getD i 0#8))) ^^^ (nb (zishB (P.getD i 0#8)) *
      nb (xishB (Q.getD i 0#8))) = nb ((xishB (P.getD i 0#8) && zishB (Q.getD i 0#8)) ^^
      (zishB (P.getD i 0#8) && xishB (Q.getD i 0#8))) := fun i => by
    cases xishB (P.getD i 0#8) <;> cases zishB (Q.getD i 0#8) <;> cases zishB (P.getD i 0#8) <;>
      cases xishB (Q.getD i 0#8) <;> rfl
  simp only [this]
  rw [xorUpTo_nb, hq, ← foldl_finB]
  rfl

theorem nb_one {c : Bool} (h : nb c = 1) : c = true := by cases c <;> simp_all [nb]

/-- The rows, from words. -/
def rowsAt (n m : Nat) (W : Nat → Nat → Word) : List (Pauli n) :=
  (List.range m).map fun r => ⟨fun i => bit (W (i.val + 1) 1) r, fun i => bit (W (i.val + 1) 0) r⟩

theorem rowsOf_eq (input : Word) : rowsOf input = rowsAt (qubits input) (rowCount input) (wordOf input) := rfl

theorem commutes_of_zero {n m : Nat} (W : Nat → Nat → Word)
    (len : ∀ i, i < n → (W (i + 1) 0).length = m ∧ (W (i + 1) 1).length = m) (p : Pauli n)
    (z : natSyn (fun i => binary (W (i + 1) 0)) (fun i => binary (W (i + 1) 1)) p = 0) : Commutes (rowsAt n m W) p := by
  intro r hr
  simp only [rowsAt, List.mem_map, List.mem_range] at hr
  obtain ⟨k, hk, rfl⟩ := hr
  rw [omega_row (fun i => W (i + 1) 0) (fun i => W (i + 1) 1) len p k hk, z, Nat.zero_testBit]

/-- **The theorem.** If the witness checker says 1, the rows of the input commute with one another, and some
Pauli of weight at most `2 * halfOf input + 1` is a logical operator for them. -/
theorem witness_pass (input : List Byte) (one : witness.run input = 1) :
    Valid (rowsOf input) ∧ ∃ p, Logical (rowsOf input) p ∧ p.weight ≤ 2 * halfOf input + 1 := by
  have inv := inv_foldW input _ _ inv_startW
  generalize hs : input.foldl Split.read Split.start = s at inv
  generalize he : input.foldl witness.onByte witness.start = env at inv
  have run : witness.run input = ((witness.plus.eval env : Nat) : Int) - witness.minus.eval env := by
    rw [← he]; rfl
  rw [run] at one
  have m0 : witness.minus.eval env = 0 := rfl
  have plus : witness.plus.eval env = 1 := by rw [m0] at one; omega
  simp only [witness, Expr.eval, eval_eqE, eval_V] at plus
  have b1 : (env 7 == 1) = true := by cases h : (env 7 == 1) <;> simp_all
  have b2 : (env 9 == 5) = true := by cases h : (env 9 == 5) <;> simp_all
  simp only [beq_iff_eq] at b1 b2
  have ⟨_, r⟩ := inv.2.2 b1
  obtain ⟨_, _, _, _, r5, _, r7, r8, r9, _, r11⟩ := r
  have ⟨hd, _, tabs⟩ := r5 (by omega)
  have ⟨_, e13, dlen⟩ := r7 (by omega)
  have pl := r8 (by omega)
  have ⟨ql, rl⟩ := r9 (by omega)
  have ⟨e14, mt⟩ := r11 b2
  rw [b2, e14] at dlen
  have word_eq : ∀ k j, k < s.done.length → wordOf input k j = cell s.done k j := by
    intro k j hk
    simp only [wordOf, lines_eq, hs, cell, List.getD_eq_getElem?_getD, List.getElem?_append_left hk]
  have n256 := hd.2.2.2.2.2.1
  have m62 := hd.2.2.2.2.2.2.2.1
  have nq : env 10 = qubits input := by rw [hd.2.1, qubits, word_eq 0 0 (by simp at dlen; omega)]
  have mq : env 11 = rowCount input := by rw [hd.2.2.1, rowCount, word_eq 0 1 (by simp at dlen; omega)]
  have tq : env 12 = halfOf input := by rw [hd.2.2.2.1, halfOf, word_eq 0 2 (by simp at dlen; omega)]
  have dl : s.done.length = env 10 + 3 + env 11 := by simp at dlen; omega
  rw [rowsOf_eq, ← tq]
  unfold TabsW at tabs
  unfold MatchW at mt
  unfold RLinesW at rl
  unfold PLineW at pl
  unfold QLineW at ql
  rw [e14] at mt rl
  rw [e13] at tabs
  generalize hW : wordOf input = W at word_eq
  rw [← nq, ← mq]
  generalize hn : env 10 = n at *
  generalize hm : env 11 = m at *
  -- The tables are the qubit lines.
  have cols : ∀ i, i < n → tabXW env i = binary (W (i + 1) 0) ∧ tabZW env i = binary (W (i + 1) 1) ∧
      (W (i + 1) 0).length = m ∧ (W (i + 1) 1).length = m := by
    intro i hi
    rw [word_eq _ _ (by omega), word_eq _ _ (by omega)]
    exact tabs i (by omega)
  have len : ∀ i, i < n → (W (i + 1) 0).length = m ∧ (W (i + 1) 1).length = m := fun i hi =>
    ⟨(cols i hi).2.2.1, (cols i hi).2.2.2⟩
  -- A word of n letters with syndrome zero is a Pauli that commutes with every row.
  have comm : ∀ w : Word, w.length = n → wsyn (tabXW env) (tabZW env) w = 0 → Commutes (rowsAt n m W) (pauliOf n w) := by
    intro w hw z
    apply commutes_of_zero W len
    rw [wsyn_natSyn _ _ w hw (by omega), natSyn_congr _ _ (fun i => binary (W (i + 1) 0)) (fun i => binary (W (i + 1) 1))
      (fun i hi => ⟨(cols i hi).1, (cols i hi).2.1⟩)] at z
    exact z
  obtain ⟨pa, pb, pc, _⟩ := pl
  obtain ⟨qa, qb, qc⟩ := ql
  -- Each row is the row line that stands for it.
  have rows : ∀ k, k < m → (rowsAt n m W)[k]? = some (pauliOf n (cell s.done (n + 3 + k) 0)) := by
    intro k hk
    simp only [rowsAt, List.getElem?_map, List.getElem?_range hk, Option.map_some, Option.some.injEq]
    have bits : ∀ i, i < n → bit (W (i + 1) 1) k = xishB ((cell s.done (n + 3 + k) 0).getD i 0#8) ∧
        bit (W (i + 1) 0) k = zishB ((cell s.done (n + 3 + k) 0).getD i 0#8) := by
      intro i hi
      have ⟨mx, mz⟩ := mt i (by omega)
      rw [(cols i hi).2.1] at mx
      rw [(cols i hi).1] at mz
      have lx : (colW xishB (rowsDone s.done n m) i).length = m := by rw [colW_length, rowsDone_length]
      have lz : (colW zishB (rowsDone s.done n m) i).length = m := by rw [colW_length, rowsDone_length]
      have bx := congrArg (·.testBit (m - 1 - k)) mx
      have bz := congrArg (·.testBit (m - 1 - k)) mz
      simp only [testBit_binary, lx, lz, (len i hi).1, (len i hi).2, show m - 1 - k < m by omega, decide_true,
        Bool.true_and, show m - 1 - (m - 1 - k) = k by omega] at bx bz
      rw [← bx, ← bz, bit_colW _ _ _ _ (by rw [rowsDone_length]; exact hk),
        bit_colW _ _ _ _ (by rw [rowsDone_length]; exact hk)]
      simp only [rowsDone, List.getD_eq_getElem?_getD, List.getElem?_map, List.getElem?_range hk, Option.map_some,
        Option.getD_some]
      simp
    apply Pauli.ext' <;> intro i
    · exact (bits i.val i.isLt).1
    · exact (bits i.val i.isLt).2
  have inRows : ∀ r ∈ rowsAt n m W, ∃ k, k < m ∧ r = pauliOf n (cell s.done (n + 3 + k) 0) := by
    intro r hr
    obtain ⟨k, hk, eq⟩ := List.getElem_of_mem hr
    have hk' : k < m := by simpa [rowsAt] using hk
    have := rows k hk'
    rw [List.getElem?_eq_getElem hk, Option.some.injEq] at this
    exact ⟨k, hk', eq ▸ this⟩
  refine ⟨fun r hr r' hr' => ?_, pauliOf n (cell s.done (n + 1) 0), ?_, ?_⟩
  · obtain ⟨k, hk, rfl⟩ := inRows r hr
    exact comm _ (rl k hk).1 (rl k hk).2 r' hr'
  · refine logical_of_witness (comm _ pa pb) (comm _ qa qb) (nb_one ?_)
    rw [← wOmega_eq _ _ qa]; exact qc
  · rw [weight_pauliOf _ pa]; exact pc

end X86.Count
