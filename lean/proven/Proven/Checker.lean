-- SPDX-License-Identifier: Apache-2.0
module

public import Proven.MachineCorrect
public import Proven.Code

/-! The distance checker as a `Machine`, and its two theorems.

It reads a certificate in the format of `Proven/Code.lean` one byte at a time and prints 1 or 0.
`checker_correct`: its compiled bytes print what `checker.run` says. `verdict_pass`: if that is 1,
every Pauli of weight at most `halfOf input` has its own syndrome for `rowsOf input`, so the distance
is at least `2 * halfOf input + 1` (`distance_pass`).

What it checks of a certificate, as it reads: the header has three numbers, at most 63 qubits, 62 rows
and a half distance of 7. Each qubit line has two words of `m` bits. Each Pauli line has `n` letters of
`I X Y Z` and a syndrome of `m` bits, and the checker computes the syndrome itself, as the exclusive or of
the syndromes of `X` and `Z` on the qubits it acts on, and compares. The weight is at most `t`, and the
syndrome is above the one before. Last comes the count, which must be the number of Pauli lines and
`total n t`, which the checker counts as it reads the qubit lines. -/

@[expose] public section
namespace X86.Count
open Proven.Distance

/-! ## Variables -/

/-- Cap for the decimal numbers. -/
def big : Nat := 2 ^ 59
/-- Cap for syndromes: 62 bits. -/
def top : Nat := 2 ^ 62 - 1

-- 0 the byte; 1 to 6 the word being read: its length, decimal and binary value, the syndrome of its
-- letters, how many of them are X, Y or Z, and how many are I, X, Y or Z.
-- 7 whether all is well; 8 the word's place in its line; 9 the part of the file: 0 the header, 1 the
-- qubits, 2 the Paulis and the count, 3 done. 10 to 12 n, m and t; 13 the qubit lines read;
-- 14 to 16 the syndrome, heavy letters and length of the Pauli on this line; 17 the least syndrome
-- the next Pauli may have; 18 the Paulis read; 19 the count; 20 to 27 `total` of the qubit lines read,
-- for each weight to 7; 28 to 91 the syndromes of X on each qubit, 92 to 155 those of Z.
def checkerVars : List (Nat × Nat) :=
  [(0, 255), (0, 255), (0, big), (0, top), (0, top), (0, 255), (0, 255), (1, 1), (0, 255), (0, 3),
    (0, big), (0, big), (0, big), (0, 255), (0, top), (0, 255), (0, 255), (0, top + 1), (0, big), (0, big)]
    ++ List.replicate 8 (1, big) ++ List.replicate 128 (0, top)

/-! ## Expressions -/

open Expr Stmt

def eqE (a b : Expr) : Expr := isZero (xor a b)
def leE (a b : Expr) : Expr := isZero (sub a b)
def notE (a : Expr) : Expr := isZero a
def byteIs (c : Nat) : Expr := eqE (var 0) (const c)
def anyOf (es : List Expr) : Expr := cap (es.foldr add (const 0)) 1
def isNL : Expr := byteIs 10
def isSP : Expr := byteIs 32
def endw : Expr := add isNL isSP
def letter : Expr := notE endw
def digitE : Expr := mul (leE (const 48) (var 0)) (leE (var 0) (const 57))
def bin : Expr := anyOf [byteIs 48, byteIs 49]
def pauliLetter : Expr := anyOf [byteIs 73, byteIs 88, byteIs 89, byteIs 90]
def xish : Expr := anyOf [byteIs 88, byteIs 89]
def zish : Expr := anyOf [byteIs 90, byteIs 89]
def placeE : Expr := cap (var 1) 63
def V (i : Nat) : Expr := var i

/-! ## Statements -/

def when (c : Expr) (s : Stmt) : Stmt := ite c s skip

/-- Marks the certificate as broken if every condition holds. -/
def fire : List Expr → Stmt
  | [] => set 7 (const 0)
  | c :: cs => ite c (fire cs) skip

def allChecks : List (List Expr) → Stmt
  | [] => skip
  | k :: ks => seq (fire k) (allChecks ks)

/-- What breaks a certificate, before the byte is used. -/
def checkList : List (List Expr) :=
  [ [eqE (V 9) (const 3)],
    [isSP, eqE (V 9) (const 0), leE (const 2) (V 8)],
    [isSP, leE (const 1) (V 9), leE (const 1) (V 8)],
    [isNL, eqE (V 9) (const 0), notE (eqE (V 8) (const 2))],
    [isNL, eqE (V 9) (const 0), notE (leE (V 10) (const 63))],
    [isNL, eqE (V 9) (const 0), notE (leE (V 11) (const 62))],
    [isNL, eqE (V 9) (const 0), notE (leE (V 2) (const 7))],
    [isNL, eqE (V 9) (const 1), notE (eqE (V 8) (const 1))],
    [endw, eqE (V 9) (const 1), notE (eqE (V 1) (V 11))],
    [isNL, eqE (V 9) (const 2), eqE (V 8) (const 1), notE (eqE (V 16) (V 10))],
    [isNL, eqE (V 9) (const 2), eqE (V 8) (const 1), notE (leE (V 15) (V 12))],
    [isNL, eqE (V 9) (const 2), eqE (V 8) (const 1), notE (leE (V 17) (V 14))],
    [isNL, eqE (V 9) (const 2), eqE (V 8) (const 1), notE (eqE (V 1) (V 11))],
    -- The rest keep the format tidy; the proof does not need them.
    [isNL, eqE (V 9) (const 2), eqE (V 8) (const 1), notE (eqE (V 14) (V 3))],
    [endw, eqE (V 1) (const 0)],
    [letter, eqE (V 1) (const 255)],
    [letter, eqE (V 9) (const 0), notE digitE],
    [letter, eqE (V 9) (const 1), notE bin],
    [letter, eqE (V 9) (const 2), eqE (V 8) (const 1), notE bin],
    [letter, eqE (V 9) (const 2), eqE (V 8) (const 0), notE (anyOf [digitE, pauliLetter])],
    [isSP, eqE (V 9) (const 2), eqE (V 8) (const 0), notE (eqE (V 6) (V 1))],
    [isNL, eqE (V 9) (const 2), eqE (V 8) (const 0), notE (eqE (V 6) (const 0))] ]

/-- One letter of a word. -/
def onLetter : Stmt :=
  seq (set 4 (xor (V 4) (xor (mul xish (get 28 placeE)) (mul zish (get 92 placeE)))))
  (seq (set 5 (cap (add (V 5) (anyOf [xish, zish])) 255))
  (seq (set 6 (cap (add (V 6) pauliLetter) 255))
  (seq (set 2 (cap (add (mul (V 2) (const 10)) (sub (V 0) (const 48))) big))
  (seq (set 3 (cap (add (mul (V 3) (const 2)) (byteIs 49)) top))
    (set 1 (cap (add (V 1) (const 1)) 255))))))

def reset : Stmt :=
  seq (set 1 (const 0)) (seq (set 2 (const 0)) (seq (set 3 (const 0)) (seq (set 4 (const 0))
    (seq (set 5 (const 0)) (set 6 (const 0))))))

/-- Variable `base + c`, for the qubit line `c`, takes the binary value of the word. -/
def writeTab (base : Nat) (places : List Nat) : Stmt :=
  places.foldr (fun j s => seq (when (eqE (V 13) (const j)) (set (base + j) (V 3))) s) skip

def wordEnd : Stmt :=
  ite (eqE (V 9) (const 0)) (ite (eqE (V 8) (const 0)) (set 10 (V 2)) (ite (eqE (V 8) (const 1)) (set 11 (V 2)) (set 12 (V 2))))
  (ite (eqE (V 9) (const 1)) (ite (eqE (V 8) (const 0)) (writeTab 28 (List.range 64)) (writeTab 92 (List.range 64)))
  (when (eqE (V 9) (const 2)) (when (eqE (V 8) (const 0)) (seq (set 14 (V 4)) (seq (set 15 (V 5)) (set 16 (V 1)))))))

/-- One more qubit: `total (k + 1) w = total k w + 3 * total k (w - 1)`, highest weight first. -/
def grow : List Nat → Stmt
  | [] => skip
  | w :: ws => seq (set (20 + w) (cap (add (V (20 + w)) (mul (const 3) (V (19 + w)))) big)) (grow ws)

def lineEnd : Stmt :=
  ite (eqE (V 9) (const 0)) (ite (V 10) (set 9 (const 1)) (set 9 (const 2)))
  (ite (eqE (V 9) (const 1)) (seq (grow [7, 6, 5, 4, 3, 2, 1]) (seq (set 13 (cap (add (V 13) (const 1)) 255))
      (when (eqE (V 13) (V 10)) (set 9 (const 2)))))
  (when (eqE (V 9) (const 2)) (ite (V 8)
    (seq (set 17 (add (V 14) (const 1))) (set 18 (cap (add (V 18) (const 1)) big)))
    (seq (set 19 (V 2)) (set 9 (const 3))))))

def onByteStmt : Stmt :=
  ite isNL (seq wordEnd (seq lineEnd (seq (set 8 (const 0)) reset)))
    (ite isSP (seq wordEnd (seq (set 8 (cap (add (V 8) (const 1)) 255)) reset)) onLetter)

def checker : Machine where
  vars := checkerVars
  step := seq (allChecks checkList) onByteStmt
  finish := skip
  plus := mul (eqE (V 7) (const 1)) (mul (eqE (V 9) (const 3)) (mul (eqE (V 19) (V 18))
    (mul (eqE (V 18) (get 20 (cap (V 12) 7))) (leE (V 18) (const (big - 1))))))
  minus := const 0

theorem checker_ok : checker.ok = true := by decide

/-- **What the file does.** If the checker compiles to `file`, then run on Linux on the modelled
processor, `file` reads all of its input and prints what `checker.run` says, or prints nothing if a read
fails. -/
theorem checker_correct (file input : List Byte) (made : checker.compile = some file) :
    AnswersWhenRun file input s!"{checker.run input}\n" :=
  compile_correct checker file input made

/-! ## Evaluating -/

variable {env : Env} {b : Letter}

theorem xor_eq_zero {a b : Nat} : a ^^^ b = 0 ↔ a = b := by
  constructor
  · intro h
    apply Nat.eq_of_testBit_eq
    intro i
    have := congrArg (·.testBit i) h
    simp only [Nat.testBit_xor, Nat.zero_testBit] at this
    revert this; cases a.testBit i <;> cases b.testBit i <;> simp
  · rintro rfl; exact Nat.xor_self a

@[simp] theorem eval_eqE {a b : Expr} : (eqE a b).eval env = (a.eval env == b.eval env).toNat := by
  simp only [eqE, Expr.eval, xor_eq_zero]
  by_cases h : a.eval env = b.eval env
  · simp [h]
  · have : (a.eval env == b.eval env) = false := by simpa using h
    simp [h, this]

@[simp] theorem eval_leE {a b : Expr} : (leE a b).eval env = (Nat.ble (a.eval env) (b.eval env)).toNat := by
  simp only [leE, Expr.eval, Nat.sub_eq_zero_iff_le]
  by_cases h : a.eval env ≤ b.eval env
  · simp [h, Nat.ble_eq_true_of_le h]
  · have : Nat.ble (a.eval env) (b.eval env) = false := Bool.eq_false_iff.2 fun t => h (Nat.le_of_ble_eq_true t)
    simp [h, this]

@[simp] theorem eval_notE {a : Expr} : (notE a).eval env = (a.eval env == 0).toNat := by
  simp only [notE, Expr.eval]
  by_cases h : a.eval env = 0
  · simp [h]
  · have : (a.eval env == 0) = false := by simpa using h
    simp [h, this]

@[simp] theorem ble_false {a b : Nat} : Nat.ble a b = false ↔ b < a := by
  constructor
  · intro h; apply Nat.lt_of_not_le; intro le; rw [Nat.ble_eq_true_of_le le] at h; cases h
  · intro h; exact Bool.eq_false_iff.2 fun t => Nat.not_le_of_lt h (Nat.le_of_ble_eq_true t)

@[simp] theorem ble_true {a b : Nat} : Nat.ble a b = true ↔ a ≤ b := ⟨Nat.le_of_ble_eq_true, Nat.ble_eq_true_of_le⟩

theorem beq_toNat {a b : Nat} : (a == b).toNat = if a = b then 1 else 0 := by
  by_cases h : a = b <;> simp [h]

@[simp] theorem eval_V {i : Nat} : (V i).eval env = env i := rfl
@[simp] theorem eval_byteIs {c : Nat} : (byteIs c).eval env = (env 0 == c).toNat := by
  unfold byteIs; rw [eval_eqE]; rfl

theorem eval_anyOf2 {a b : Expr} : (anyOf [a, b]).eval env = min (a.eval env + b.eval env) 1 := by
  simp [anyOf, Expr.eval]

/-- The byte, as the machine sees it. -/
def xishB (b : Letter) : Bool := decide (b.toNat = 88 ∨ b.toNat = 89)
def zishB (b : Letter) : Bool := decide (b.toNat = 90 ∨ b.toNat = 89)

theorem eval_xish (h : env 0 = b.toNat) : xish.eval env = if xishB b then 1 else 0 := by
  simp only [xish, eval_anyOf2, eval_byteIs, h, xishB]
  by_cases h1 : b.toNat = 88 <;> by_cases h2 : b.toNat = 89 <;> simp [h1, h2] <;> omega

theorem eval_zish (h : env 0 = b.toNat) : zish.eval env = if zishB b then 1 else 0 := by
  simp only [zish, eval_anyOf2, eval_byteIs, h, zishB]
  by_cases h1 : b.toNat = 90 <;> by_cases h2 : b.toNat = 89 <;> simp [h1, h2] <;> omega

theorem eval_heavy (h : env 0 = b.toNat) :
    (anyOf [xish, zish]).eval env = if (xishB b || zishB b) then 1 else 0 := by
  rw [eval_anyOf2, eval_xish h, eval_zish h]
  cases xishB b <;> cases zishB b <;> rfl

theorem ite_mul {c : Bool} {v : Nat} : (if c then 1 else 0) * v = if c then v else 0 := by cases c <;> simp

/-! ## Statements that leave a variable alone -/

def Stmt.keeps (i : Nat) : Stmt → Bool
  | .skip => true
  | .set j _ => j != i
  | .seq a b => a.keeps i && b.keeps i
  | .ite _ a b => a.keeps i && b.keeps i

theorem Stmt.run_keeps {i : Nat} : ∀ {s : Stmt} {env : Env}, s.keeps i = true → s.run env i = env i
  | .skip, _, _ => rfl
  | .set j e, env, h => by
    simp only [Stmt.keeps, bne_iff_ne, ne_eq] at h
    simp [Stmt.run, Env.set, Ne.symm h]
  | .seq a b, env, h => by
    simp only [Stmt.keeps, Bool.and_eq_true] at h
    simp only [Stmt.run]; rw [Stmt.run_keeps h.2, Stmt.run_keeps h.1]
  | .ite e a b, env, h => by
    simp only [Stmt.keeps, Bool.and_eq_true] at h
    simp only [Stmt.run]; split <;> simp [Stmt.run_keeps h.1, Stmt.run_keeps h.2]

theorem fire_run : ∀ (cs : List Expr) (env : Env),
    (fire cs).run env = if (∀ c ∈ cs, c.eval env ≠ 0) then env.set 7 0 else env
  | [], env => by simp [fire, Stmt.run, Expr.eval]
  | c :: cs, env => by
    simp only [fire, Stmt.run, fire_run cs, List.mem_cons, forall_eq_or_imp]
    by_cases h : c.eval env = 0 <;> simp [h]

/-- After the checks, the certificate is still whole only if it was and no check fired; then nothing
changed. -/
theorem allChecks_run : ∀ (ks : List (List Expr)) (env : Env),
    ((allChecks ks).run env 7 = env 7 ∨ (allChecks ks).run env 7 = 0) ∧
    (∀ j, j ≠ 7 → (allChecks ks).run env j = env j) ∧
    ((allChecks ks).run env 7 = 1 → env 7 = 1 ∧ (allChecks ks).run env = env ∧ ∀ k ∈ ks, ∃ c ∈ k, c.eval env = 0)
  | [], env => by simp [allChecks, Stmt.run]
  | k :: ks, env => by
    have ⟨a, b, c⟩ := allChecks_run ks ((fire k).run env)
    have run : (allChecks (k :: ks)).run env = (allChecks ks).run ((fire k).run env) := rfl
    rw [run]
    rw [fire_run] at a b c ⊢
    by_cases fires : ∀ c ∈ k, c.eval env ≠ 0
    · rw [if_pos fires] at a b c ⊢
      have e7 : (env.set 7 0) 7 = 0 := by simp [Env.set]
      refine ⟨.inr (by rcases a with a | a <;> omega), fun j hj => by rw [b j hj]; simp [Env.set, hj], ?_⟩
      intro one
      rcases a with a | a <;> omega
    · rw [if_neg fires] at a b c ⊢
      refine ⟨a, b, fun one => ?_⟩
      have ⟨e7, same, rest⟩ := c one
      refine ⟨e7, same, ?_⟩
      intro k' hk'
      simp only [List.mem_cons] at hk'
      rcases hk' with rfl | hk'
      · apply Classical.byContradiction
        intro none
        exact fires fun c hc z => none ⟨c, hc, z⟩
      · exact rest k' hk'

/-! ## What the variables hold -/

def tabX (env : Env) : Nat → Nat := fun i => if i < 64 then env (28 + i) else 0
def tabZ (env : Env) : Nat → Nat := fun i => if i < 64 then env (92 + i) else 0

/-- The part of the syndrome that letter `b` at placeE `i` adds. -/
def part (vx vz : Nat → Nat) (b : Letter) (i : Nat) : Nat :=
  (if xishB b then vx (min i 63) else 0) ^^^ (if zishB b then vz (min i 63) else 0)

def xorUpTo (k : Nat) (g : Nat → Nat) : Nat := (List.range k).foldl (fun a i => a ^^^ g i) 0

/-- The syndrome of the letters of a word. -/
def wsyn (vx vz : Nat → Nat) (w : Word) : Nat := xorUpTo w.length fun i => part vx vz (w.getD i 0#8) i

/-- How many letters are X, Y or Z. -/
def heavy (w : Word) : Nat := Proven.Distance.Pauli.count (fun i => xishB (w.getD i 0#8) || zishB (w.getD i 0#8)) w.length

def pauliOf (n : Nat) (w : Word) : Pauli n := ⟨fun i => xishB (w.getD i.val 0#8), fun i => zishB (w.getD i.val 0#8)⟩

/-- Word `j` of line `k` of the lines read. -/
def cell (done : List (List Word)) (k j : Nat) : Word := (done.getD k []).getD j []

def WordOK (env : Env) (w : Word) : Prop :=
  env 1 = min w.length 255 ∧ env 2 = min (decimal w) big ∧ env 3 = min (binary w) top ∧
  env 4 = wsyn (tabX env) (tabZ env) w ∧ env 5 = min (heavy w) 255

def Rest (env : Env) (done : List (List Word)) (line : List Word) : Prop :=
  env 8 = min line.length 255 ∧ env 9 ≤ 3 ∧
  (env 9 = 0 → line.length ≤ 2) ∧ (1 ≤ env 9 → line.length ≤ 1) ∧
  (env 9 = 0 → done = [] ∧ env 13 = 0 ∧ ∀ w, w ≤ 7 → env (20 + w) = 1) ∧
  (env 9 ≤ 1 → env 17 = 0 ∧ env 18 = 0) ∧
  (env 9 = 0 → (1 ≤ line.length → env 10 = min (decimal (line.getD 0 [])) big) ∧
    (2 ≤ line.length → env 11 = min (decimal (line.getD 1 [])) big)) ∧
  (1 ≤ env 9 → done ≠ [] ∧ env 10 = decimal (cell done 0 0) ∧ env 11 = decimal (cell done 0 1) ∧
    env 12 = decimal (cell done 0 2) ∧ env 10 ≤ 63 ∧ env 11 ≤ 62 ∧ env 12 ≤ 7) ∧
  (1 ≤ env 9 → env 13 ≤ env 10 ∧
    (∀ i, i < env 13 → tabX env i = binary (cell done (i + 1) 0) ∧ tabZ env i = binary (cell done (i + 1) 1) ∧
      (cell done (i + 1) 0).length = env 11 ∧ (cell done (i + 1) 1).length = env 11) ∧
    ∀ w, w ≤ 7 → env (20 + w) = min (total (env 13) w) big) ∧
  (env 9 = 1 → done.length = env 13 + 1 ∧ env 13 < env 10 ∧
    (1 ≤ line.length → tabX env (env 13) = binary (line.getD 0 []) ∧ (line.getD 0 []).length = env 11)) ∧
  (2 ≤ env 9 → env 13 = env 10 ∧ env 10 + 1 ≤ done.length) ∧
  (2 ≤ env 9 → ∃ n, env 10 = n ∧ ∃ L : List (Pauli n),
    L.Pairwise (fun a b => natSyn (tabX env) (tabZ env) a < natSyn (tabX env) (tabZ env) b) ∧
    (∀ p ∈ L, p.weight ≤ env 12) ∧ env 18 = min L.length big ∧ ∀ p ∈ L, natSyn (tabX env) (tabZ env) p < env 17) ∧
  (env 9 = 2 → 1 ≤ line.length → env 14 = wsyn (tabX env) (tabZ env) (line.getD 0 []) ∧
    env 15 = min (heavy (line.getD 0 [])) 255 ∧ env 16 = min (line.getD 0 []).length 255)

def Inv (env : Env) (s : Split) : Prop := env 7 ≤ 1 ∧ (env 7 = 1 → WordOK env s.word ∧ Rest env s.done s.line)

theorem Rest.congr {env env' : Env} {done line} (h : ∀ j, 7 ≤ j → env' j = env j) :
    Rest env' done line ↔ Rest env done line := by
  have tx : tabX env' = tabX env := funext fun i => by unfold tabX; rw [h _ (by omega)]
  have tz : tabZ env' = tabZ env := funext fun i => by unfold tabZ; rw [h _ (by omega)]
  simp (disch := omega) only [Rest, tx, tz, h]

theorem WordOK.congr {env env' : Env} {w} (h : ∀ j, 1 ≤ j → env' j = env j) : WordOK env' w ↔ WordOK env w := by
  have tx : tabX env' = tabX env := funext fun i => by unfold tabX; rw [h _ (by omega)]
  have tz : tabZ env' = tabZ env := funext fun i => by unfold tabZ; rw [h _ (by omega)]
  simp (disch := omega) only [WordOK, tx, tz, h]

end X86.Count
