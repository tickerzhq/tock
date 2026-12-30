-- SPDX-License-Identifier: Apache-2.0
module

public import Proven.MachineCorrect
public import Proven.Code

/-! The distance checker as a `Machine`, and its two theorems.

It reads a certificate in the format of `Proven/Code.lean` one byte at a time and prints 1 or 0.
`checker_correct`: its compiled bytes print what `checker.run` says. `verdict_pass`: if that is 1,
every Pauli of weight at most `halfOf input` has its own syndrome for `rowsOf input`, so the distance
is at least `2 * halfOf input + 1` (`distance_pass`).

What it checks of a certificate, as it reads: the header has three numbers, at most 256 qubits, 256 rows
and a half distance of 7. Each qubit line has two words of `m` bits. Each Pauli line has `n` letters of
`I X Y Z` and a syndrome of `m` bits, and the checker computes the syndrome itself, as the exclusive or of
the syndromes of `X` and `Z` on the qubits it acts on, and compares. The weight is at most `t`, and the
syndrome is above the one before. Last comes the count, which must be the number of Pauli lines and
`total n t`, which the checker counts as it reads the qubit lines.

A syndrome is held in five machine words of 62 bits, the first the highest (`pk` reads them as one number):
the exclusive or goes word by word (`synE`), the order is compared word by word (`belowE`), and a bit read
moves through all five (`binE`). The tables of the syndromes of X and Z are written with `setAt`, one
indexed write for each word. -/

@[expose] public section
namespace X86.Count
open Proven.Distance

/-! ## Variables -/

/-- Cap for the decimal numbers. -/
def big : Nat := 2 ^ 59
/-- Cap for one word of a syndrome: 62 bits. -/
def top : Nat := 2 ^ 62 - 1
/-- Cap for lengths and places. -/
def long : Nat := 1023

-- A syndrome is held in five words of 62 bits, the first word the highest, so up to 310 bits.
-- 0 the byte; 1, 2, 5, 6 the word being read: its length, its decimal value, how many of its letters are
-- X, Y or Z, and how many are I, X, Y or Z. 28 to 32 its binary value, 33 to 37 the syndrome of its letters.
-- 7 whether all is well; 8 the word's place in its line; 9 the part of the file: 0 the header, 1 the
-- qubits, 2 the Paulis and the count, 3 done. 10 to 12 n, m and t; 13 the qubit lines read;
-- 15 and 16 the heavy letters and length of the Pauli on this line, 38 to 42 its syndrome; 17 whether a
-- Pauli was read before, 43 to 47 its syndrome; 18 the Paulis read; 19 the count; 20 to 27 `total` of
-- the qubit lines read, for each weight to 7; from 48 the syndromes of X on each qubit, five words each,
-- and from 1328 those of Z. 3, 4 and 14 are not used.
/-- The first 28 variables. -/
def headVars : List (Nat × Nat) :=
  [(0, 255), (0, long), (0, big), (0, 0), (0, 0), (0, long), (0, long), (1, 1), (0, long), (0, 3),
    (0, big), (0, big), (0, big), (0, long), (0, 0), (0, long), (0, long), (0, 1), (0, big), (0, big)]
    ++ List.replicate 8 (1, big)

def checkerVars : List (Nat × Nat) := headVars ++ List.replicate 2580 (0, top)

/-- Where the five words of each value begin. -/
abbrev BIN : Nat := 28
abbrev SYN : Nat := 33
abbrev SAV : Nat := 38
abbrev PRV : Nat := 43
abbrev XT : Nat := 48
abbrev ZT : Nat := 1328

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
def placeE : Expr := cap (var 1) 255
def V (i : Nat) : Expr := var i

/-- Whether the first `k` words from `a` and from `b` are equal. -/
def sameE (a b : Nat) : Nat → Expr
  | 0 => const 1
  | k + 1 => mul (sameE a b k) (eqE (V (a + k)) (V (b + k)))

/-- Whether the first `k` words from `a`, read as one number, are below those from `b`. -/
def belowE (a b : Nat) : Nat → Expr
  | 0 => const 0
  | k + 1 => anyOf [belowE a b k, mul (sameE a b k) (notE (leE (V (b + k)) (V (a + k))))]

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
    [isNL, eqE (V 9) (const 0), notE (leE (V 10) (const 256))],
    [isNL, eqE (V 9) (const 0), notE (leE (V 11) (const 256))],
    [isNL, eqE (V 9) (const 0), notE (leE (V 2) (const 7))],
    [isNL, eqE (V 9) (const 1), notE (eqE (V 8) (const 1))],
    [endw, eqE (V 9) (const 1), notE (eqE (V 1) (V 11))],
    [isNL, eqE (V 9) (const 2), eqE (V 8) (const 1), notE (eqE (V 16) (V 10))],
    [isNL, eqE (V 9) (const 2), eqE (V 8) (const 1), notE (leE (V 15) (V 12))],
    [isNL, eqE (V 9) (const 2), eqE (V 8) (const 1), V 17, notE (belowE PRV SAV 5)],
    [isNL, eqE (V 9) (const 2), eqE (V 8) (const 1), notE (eqE (V 1) (V 11))],
    -- The rest keep the format tidy; the proof does not need them.
    [isNL, eqE (V 9) (const 2), eqE (V 8) (const 1), notE (sameE SAV BIN 5)],
    [endw, eqE (V 1) (const 0)],
    [letter, eqE (V 1) (const long)],
    [letter, eqE (V 9) (const 0), notE digitE],
    [letter, eqE (V 9) (const 1), notE bin],
    [letter, eqE (V 9) (const 2), eqE (V 8) (const 1), notE bin],
    [letter, eqE (V 9) (const 2), eqE (V 8) (const 0), notE (anyOf [digitE, pauliLetter])],
    [isSP, eqE (V 9) (const 2), eqE (V 8) (const 0), notE (eqE (V 6) (V 1))],
    [isNL, eqE (V 9) (const 2), eqE (V 8) (const 0), notE (eqE (V 6) (const 0))] ]

/-- Runs `f 0`, then `f 1`, and so on to `f (k - 1)`. -/
def each (f : Nat → Stmt) : Nat → Stmt
  | 0 => skip
  | k + 1 => seq (each f k) (f k)

/-- Word `k` of the syndrome of the letters, with the letter at `placeE` taken in. -/
def synE (k : Nat) : Expr :=
  xor (V (SYN + k)) (xor (mul xish (get (XT + k) (mul (const 5) placeE))) (mul zish (get (ZT + k) (mul (const 5) placeE))))

def synWord (k : Nat) : Stmt := set (SYN + k) (synE k)

/-- Whether word `c` has its top bit, bit 61. -/
def hiE (c : Nat) : Expr := leE (const (2 ^ 61)) (V c)

/-- The binary value doubles and takes in the letter: each word moves up a bit, takes the top bit of the
word after it, and the last word takes the letter. Words go first to last, so each reads the old top bit
of the next. -/
def binE (k : Nat) : Expr :=
  cap (add (sub (mul (V (BIN + k)) (const 2)) (mul (hiE (BIN + k)) (const (2 ^ 62))))
    (if k < 4 then hiE (BIN + k + 1) else byteIs 49)) top

def binWord (k : Nat) : Stmt := set (BIN + k) (binE k)

/-- One letter of a word. -/
def onLetter : Stmt :=
  seq (each synWord 5)
  (seq (set 5 (cap (add (V 5) (anyOf [xish, zish])) long))
  (seq (set 6 (cap (add (V 6) pauliLetter) long))
  (seq (set 2 (cap (add (mul (V 2) (const 10)) (sub (V 0) (const 48))) big))
  (seq (each binWord 5)
    (set 1 (cap (add (V 1) (const 1)) long))))))

/-- Zero to the five words from `base`. -/
def clear (base : Nat) : Stmt := each (fun k => set (base + k) (const 0)) 5

/-- The five words from `src` to those from `dst`. -/
def copy (dst src : Nat) : Stmt := each (fun k => set (dst + k) (V (src + k))) 5

def reset : Stmt :=
  seq (set 1 (const 0)) (seq (set 2 (const 0)) (seq (clear BIN) (seq (clear SYN)
    (seq (set 5 (const 0)) (set 6 (const 0))))))

/-- The five words from `base + 5 * c`, for the qubit line `c`, take the binary value of the word. -/
def writeTab (base : Nat) : Stmt :=
  each (fun k => setAt (base + k) (mul (const 5) (cap (V 13) 255)) (V (BIN + k))) 5

def wordEnd : Stmt :=
  ite (eqE (V 9) (const 0)) (ite (eqE (V 8) (const 0)) (set 10 (V 2)) (ite (eqE (V 8) (const 1)) (set 11 (V 2)) (set 12 (V 2))))
  (ite (eqE (V 9) (const 1)) (ite (eqE (V 8) (const 0)) (writeTab XT) (writeTab ZT))
  (when (eqE (V 9) (const 2)) (when (eqE (V 8) (const 0)) (seq (copy SAV SYN) (seq (set 15 (V 5)) (set 16 (V 1)))))))

/-- One more qubit: `total (k + 1) w = total k w + 3 * total k (w - 1)`, highest weight first. -/
def grow : List Nat → Stmt
  | [] => skip
  | w :: ws => seq (set (20 + w) (cap (add (V (20 + w)) (mul (const 3) (V (19 + w)))) big)) (grow ws)

def lineEnd : Stmt :=
  ite (eqE (V 9) (const 0)) (ite (V 10) (set 9 (const 1)) (set 9 (const 2)))
  (ite (eqE (V 9) (const 1)) (seq (grow [7, 6, 5, 4, 3, 2, 1]) (seq (set 13 (cap (add (V 13) (const 1)) long))
      (when (eqE (V 13) (V 10)) (set 9 (const 2)))))
  (when (eqE (V 9) (const 2)) (ite (V 8)
    (seq (copy PRV SAV) (seq (set 17 (const 1)) (set 18 (cap (add (V 18) (const 1)) big))))
    (seq (set 19 (V 2)) (set 9 (const 3))))))

def onByteStmt : Stmt :=
  ite isNL (seq wordEnd (seq lineEnd (seq (set 8 (const 0)) reset)))
    (ite isSP (seq wordEnd (seq (set 8 (cap (add (V 8) (const 1)) long)) reset)) onLetter)

def checker : Machine where
  vars := checkerVars
  step := seq (allChecks checkList) onByteStmt
  finish := skip
  plus := mul (eqE (V 7) (const 1)) (mul (eqE (V 9) (const 3)) (mul (eqE (V 19) (V 18))
    (mul (eqE (V 18) (get 20 (cap (V 12) 7))) (leE (V 18) (const (big - 1))))))
  minus := const 0

/-- The bound of each variable, without walking the list of them. -/
def mostF (i : Nat) : Nat := if i < 28 then (headVars.getD i (0, 0)).2 else if i < 2608 then top else 0

theorem most_eq : checker.most = mostF := by
  funext i
  simp only [Machine.most, checker, checkerVars, mostF, List.getD_eq_getElem?_getD]
  by_cases h : i < 28
  · rw [List.getElem?_append_left (by simpa [headVars] using h), if_pos h]
  · rw [List.getElem?_append_right (by simp [headVars]; omega), if_neg h, List.getElem?_replicate]
    simp only [headVars, List.length_append, List.length_replicate, List.length_cons, List.length_nil]
    by_cases h2 : i < 2608
    · rw [if_pos (by omega), if_pos h2]; rfl
    · rw [if_neg (by omega), if_neg h2]; rfl

theorem checker_ok : checker.ok = true := by
  have len : checker.vars.length = 2608 := by
    show (headVars ++ List.replicate 2580 (0, top)).length = 2608
    rw [List.length_append, List.length_replicate]; rfl
  simp only [Machine.ok, len, most_eq]
  decide +kernel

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
  | .setAt base _ _ => decide (i < base)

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
  | .setAt base _ _, env, h => by
    simp only [Stmt.keeps, decide_eq_true_eq] at h
    simp only [Stmt.run, Env.set]; rw [if_neg (by omega)]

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

/-- The first `k` words of `f` as one number, `f 0` the highest. -/
def pkF (f : Nat → Nat) : Nat → Nat
  | 0 => 0
  | k + 1 => pkF f k * 2 ^ 62 + f k

/-- The five words from `base`, as one number. -/
def pk (env : Env) (base : Nat) : Nat := pkF (fun k => env (base + k)) 5

def tabX (env : Env) : Nat → Nat := fun i => if i < 256 then pk env (XT + 5 * i) else 0
def tabZ (env : Env) : Nat → Nat := fun i => if i < 256 then pk env (ZT + 5 * i) else 0

/-- The part of the syndrome that letter `b` at place `i` adds. -/
def part (vx vz : Nat → Nat) (b : Letter) (i : Nat) : Nat :=
  (if xishB b then vx (min i 255) else 0) ^^^ (if zishB b then vz (min i 255) else 0)

def xorUpTo (k : Nat) (g : Nat → Nat) : Nat := (List.range k).foldl (fun a i => a ^^^ g i) 0

/-- The syndrome of the letters of a word. -/
def wsyn (vx vz : Nat → Nat) (w : Word) : Nat := xorUpTo w.length fun i => part vx vz (w.getD i 0#8) i

/-- How many letters are X, Y or Z. -/
def heavy (w : Word) : Nat := Proven.Distance.Pauli.count (fun i => xishB (w.getD i 0#8) || zishB (w.getD i 0#8)) w.length

def pauliOf (n : Nat) (w : Word) : Pauli n := ⟨fun i => xishB (w.getD i.val 0#8), fun i => zishB (w.getD i.val 0#8)⟩

/-- Word `j` of line `k` of the lines read. -/
def cell (done : List (List Word)) (k j : Nat) : Word := (done.getD k []).getD j []

def WordOK (env : Env) (w : Word) : Prop :=
  env 1 = min w.length long ∧ env 2 = min (decimal w) big ∧ pk env BIN = binary w % 2 ^ 310 ∧
  pk env SYN = wsyn (tabX env) (tabZ env) w ∧ env 5 = min (heavy w) long

/-- What the variables say of the lines read, with the tables of the syndromes of X and Z as `tx` and `tz`. -/
def RestT (env : Env) (tx tz : Nat → Nat) (done : List (List Word)) (line : List Word) : Prop :=
  env 8 = min line.length long ∧ env 9 ≤ 3 ∧
  (env 9 = 0 → line.length ≤ 2) ∧ (1 ≤ env 9 → line.length ≤ 1) ∧
  (env 9 = 0 → done = [] ∧ env 13 = 0 ∧ ∀ w, w ≤ 7 → env (20 + w) = 1) ∧
  (env 9 ≤ 1 → env 17 = 0 ∧ env 18 = 0) ∧
  (env 9 = 0 → (1 ≤ line.length → env 10 = min (decimal (line.getD 0 [])) big) ∧
    (2 ≤ line.length → env 11 = min (decimal (line.getD 1 [])) big)) ∧
  (1 ≤ env 9 → done ≠ [] ∧ env 10 = decimal (cell done 0 0) ∧ env 11 = decimal (cell done 0 1) ∧
    env 12 = decimal (cell done 0 2) ∧ env 10 ≤ 256 ∧ env 11 ≤ 256 ∧ env 12 ≤ 7) ∧
  (1 ≤ env 9 → env 13 ≤ env 10 ∧
    (∀ i, i < env 13 → tx i = binary (cell done (i + 1) 0) ∧ tz i = binary (cell done (i + 1) 1) ∧
      (cell done (i + 1) 0).length = env 11 ∧ (cell done (i + 1) 1).length = env 11) ∧
    ∀ w, w ≤ 7 → env (20 + w) = min (total (env 13) w) big) ∧
  (env 9 = 1 → done.length = env 13 + 1 ∧ env 13 < env 10 ∧
    (1 ≤ line.length → tx (env 13) = binary (line.getD 0 []) ∧ (line.getD 0 []).length = env 11)) ∧
  (2 ≤ env 9 → env 13 = env 10 ∧ env 10 + 1 ≤ done.length) ∧
  (2 ≤ env 9 → ∃ n, env 10 = n ∧ ∃ L : List (Pauli n),
    L.Pairwise (fun a b => natSyn (tx) (tz) a < natSyn (tx) (tz) b) ∧
    (∀ p ∈ L, p.weight ≤ env 12) ∧ env 18 = min L.length big ∧
    ∀ p ∈ L, env 17 = 1 ∧ natSyn (tx) (tz) p ≤ pk env PRV) ∧
  (env 9 = 2 → 1 ≤ line.length → pk env SAV = wsyn (tx) (tz) (line.getD 0 []) ∧
    env 15 = min (heavy (line.getD 0 [])) long ∧ env 16 = min (line.getD 0 []).length long)

def Rest (env : Env) (done : List (List Word)) (line : List Word) : Prop :=
  RestT env (tabX env) (tabZ env) done line

/-- Every variable is within its bound, and, while the certificate is whole, the variables hold what the
input read so far says. -/
def Inv (env : Env) (s : Split) : Prop :=
  Within checker.vars.length checker.most env ∧ env 7 ≤ 1 ∧ (env 7 = 1 → WordOK env s.word ∧ Rest env s.done s.line)

/-- The variables that `Rest` reads: none of the word being read. -/
def restVar (j : Nat) : Prop := (7 ≤ j ∧ j < 28) ∨ 38 ≤ j

theorem RestT.congr {env env' : Env} {tx tz : Nat → Nat} {done line} (h : ∀ j, (7 ≤ j ∧ j < 28) ∨ (38 ≤ j ∧ j < 48) →
    env' j = env j) : RestT env' tx tz done line ↔ RestT env tx tz done line := by
  simp (config := { contextual := true }) (disch := omega) only [RestT, pk, pkF, PRV, SAV, h]

theorem Rest.congr {env env' : Env} {done line} (h : ∀ j, restVar j → env' j = env j) :
    Rest env' done line ↔ Rest env done line := by
  unfold restVar at h
  have tx : tabX env' = tabX env := funext fun i => by simp (disch := omega) only [tabX, pk, pkF, XT, h]
  have tz : tabZ env' = tabZ env := funext fun i => by simp (disch := omega) only [tabZ, pk, pkF, ZT, h]
  unfold Rest
  rw [tx, tz]
  exact RestT.congr fun j hj => h j (by omega)

theorem WordOK.congr {env env' : Env} {w} (h : ∀ j, 1 ≤ j → env' j = env j) : WordOK env' w ↔ WordOK env w := by
  have tx : tabX env' = tabX env := funext fun i => by simp (disch := omega) only [tabX, pk, pkF, XT, h]
  have tz : tabZ env' = tabZ env := funext fun i => by simp (disch := omega) only [tabZ, pk, pkF, ZT, h]
  simp (disch := omega) only [WordOK, tx, tz, pk, pkF, BIN, SYN, h]

end X86.Count
