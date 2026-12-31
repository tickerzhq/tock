-- SPDX-License-Identifier: Apache-2.0
module

public import Proven.Checker
public import Proven.Logical

/-! The witness checker as a `Machine`: the upper bound on the distance, read from the same rows as the
distance checker.

## The format

```
n m t                     the qubits, the check rows and the half distance, in decimal
x z                       one line per qubit, as in the certificate of the distance checker
...
P                         n letters of I X Y Z: a Pauli that commutes with every row
Q                         n letters: one that commutes with every row and not with P
R                         n letters, one line for each row in order: the row itself
...
```

The header and the qubit lines are read by the same reader as the distance checker (`Proven/Code.lean`), so a
witness that starts with the same lines as a certificate is about the same rows. The checker reads one byte at a
time and prints 1 or 0. It checks, as it reads: at most 256 qubits, 1 to 62 rows, a half distance of at most 255;
two words of `m` bits on each qubit line; `P`, `Q` and each `R` of `n` letters; the syndrome of `P` and of `Q`
zero, computed from the tables as the distance checker does; `P` of weight at most `2 * t + 1`; `P` and `Q`
anticommute, from the letters of `P` that it keeps; the syndrome of each `R` zero; and, letter by letter, that the
`R` lines put together are the tables, so that each `R` is the row it stands for. Then nothing more.

`witness_pass` in `Proven/WitnessCorrect.lean`: a 1 means the rows commute with one another and `P` is a logical
operator of weight at most `2 * halfOf input + 1`. A syndrome fits one machine word here, which is why `m` is at
most 62. -/

@[expose] public section
namespace X86.Count
open Proven.Distance Expr Stmt

-- 0 the byte; 1 the length of the word being read, 2 its decimal value, 3 the syndrome of its letters, 4 its
-- binary value, 5 how many of its letters are X, Y or Z, 6 the product of its letters with those of P.
-- 7 whether all is well; 8 the word's place in its line; 9 the part of the file: 0 the header, 1 the qubits,
-- 2 P, 3 Q, 4 the rows, 5 done. 10 to 12 n, m and t; 13 the qubit lines read; 14 the row lines read; 15 not
-- used. From 16 the syndromes of X on each qubit, from 272 those of Z, from 528 the X and from 784 the Z part of
-- P, from 1040 the X and from 1296 the Z part of the rows read so far, a column for each qubit.
abbrev WX : Nat := 16
abbrev WZ : Nat := 272
abbrev WPX : Nat := 528
abbrev WPZ : Nat := 784
abbrev WCX : Nat := 1040
abbrev WCZ : Nat := 1296

def witnessHead : List (Nat × Nat) :=
  [(0, 255), (0, long), (0, big), (0, top), (0, top), (0, long), (0, 1), (1, 1), (0, long), (0, 5),
    (0, big), (0, big), (0, big), (0, long), (0, long), (0, 0)]

def witnessVars : List (Nat × Nat) :=
  witnessHead ++ List.replicate 512 (0, top) ++ List.replicate 512 (0, 1) ++ List.replicate 512 (0, top)

/-- The syndrome of the letters, with the letter at `placeE` taken in. -/
def wsynE : Expr := xor (V 3) (xor (mul xish (get WX placeE)) (mul zish (get WZ placeE)))

/-- The product with `P` of the letters, with the letter at `placeE` taken in. -/
def womE : Expr := xor (V 6) (xor (mul (get WPX placeE) zish) (mul (get WPZ placeE) xish))

/-- A column of the rows read, with one more bit. -/
def colE (base : Nat) (b : Expr) : Expr := cap (add (mul (get base placeE) (const 2)) b) top

def wOnLetter : Stmt :=
  seq (set 3 wsynE)
  (seq (set 5 (cap (add (V 5) (anyOf [xish, zish])) long))
  (seq (set 2 (cap (add (mul (V 2) (const 10)) (sub (V 0) (const 48))) big))
  (seq (set 4 (cap (add (mul (V 4) (const 2)) (byteIs 49)) top))
  (seq (ite (eqE (V 9) (const 2)) (seq (setAt WPX placeE xish) (setAt WPZ placeE zish))
    (ite (eqE (V 9) (const 3)) (set 6 womE)
    (when (eqE (V 9) (const 4)) (seq (setAt WCX placeE (colE WCX xish)) (setAt WCZ placeE (colE WCZ zish))))))
    (set 1 (cap (add (V 1) (const 1)) long))))))

def wReset : Stmt :=
  seq (set 1 (const 0)) (seq (set 2 (const 0)) (seq (set 3 (const 0)) (seq (set 4 (const 0))
    (seq (set 5 (const 0)) (set 6 (const 0))))))

def wWordEnd : Stmt :=
  ite (eqE (V 9) (const 0)) (ite (eqE (V 8) (const 0)) (set 10 (V 2)) (ite (eqE (V 8) (const 1)) (set 11 (V 2)) (set 12 (V 2))))
  (when (eqE (V 9) (const 1)) (ite (eqE (V 8) (const 0)) (setAt WX (cap (V 13) 255) (V 4)) (setAt WZ (cap (V 13) 255) (V 4))))

def wLineEnd : Stmt :=
  ite (eqE (V 9) (const 0)) (set 9 (const 1))
  (ite (eqE (V 9) (const 1)) (seq (set 13 (cap (add (V 13) (const 1)) long)) (when (eqE (V 13) (V 10)) (set 9 (const 2))))
  (ite (eqE (V 9) (const 2)) (set 9 (const 3))
  (ite (eqE (V 9) (const 3)) (set 9 (const 4))
  (when (eqE (V 9) (const 4)) (seq (set 14 (cap (add (V 14) (const 1)) long)) (when (eqE (V 14) (V 11)) (set 9 (const 5))))))))

/-- What breaks a witness, before the byte is used. -/
def wCheckList : List (List Expr) :=
  [ [eqE (V 9) (const 5)],
    [isSP, eqE (V 9) (const 0), leE (const 2) (V 8)],
    [isSP, eqE (V 9) (const 1), leE (const 1) (V 8)],
    [isSP, leE (const 2) (V 9)],
    [isNL, eqE (V 9) (const 0), notE (eqE (V 8) (const 2))],
    [isNL, eqE (V 9) (const 0), notE (leE (V 10) (const 256))],
    [isNL, eqE (V 9) (const 0), notE (V 10)],
    [isNL, eqE (V 9) (const 0), notE (leE (V 11) (const 62))],
    [isNL, eqE (V 9) (const 0), notE (V 11)],
    [isNL, eqE (V 9) (const 0), notE (leE (V 2) (const 255))],
    [isNL, eqE (V 9) (const 1), notE (eqE (V 8) (const 1))],
    [endw, eqE (V 9) (const 1), notE (eqE (V 1) (V 11))],
    [isNL, leE (const 2) (V 9), notE (eqE (V 1) (V 10))],
    [letter, leE (const 2) (V 9), leE (V 10) (V 1)],
    [isNL, eqE (V 9) (const 2), V 3],
    [isNL, eqE (V 9) (const 2), notE (leE (V 5) (add (mul (const 2) (V 12)) (const 1)))],
    [isNL, eqE (V 9) (const 3), V 3],
    [isNL, eqE (V 9) (const 3), notE (V 6)],
    [isNL, eqE (V 9) (const 4), V 3],
    [letter, eqE (V 9) (const 4), eqE (add (V 14) (const 1)) (V 11), notE (eqE (colE WCX xish) (get WZ placeE))],
    [letter, eqE (V 9) (const 4), eqE (add (V 14) (const 1)) (V 11), notE (eqE (colE WCZ zish) (get WX placeE))],
    -- The rest keep the format tidy; the proof does not need them.
    [endw, eqE (V 1) (const 0)],
    [letter, eqE (V 1) (const long)],
    [letter, eqE (V 9) (const 0), notE digitE],
    [letter, eqE (V 9) (const 1), notE bin],
    [letter, leE (const 2) (V 9), notE pauliLetter] ]

def wOnByte : Stmt :=
  ite isNL (seq wWordEnd (seq wLineEnd (seq (set 8 (const 0)) wReset)))
    (ite isSP (seq wWordEnd (seq (set 8 (cap (add (V 8) (const 1)) long)) wReset)) wOnLetter)

def witness : Machine where
  vars := witnessVars
  step := seq (allChecks wCheckList) wOnByte
  finish := skip
  plus := mul (eqE (V 7) (const 1)) (eqE (V 9) (const 5))
  minus := const 0

/-- The bound of each variable, without walking the list of them. -/
def wMostF (i : Nat) : Nat :=
  if i < 16 then (witnessHead.getD i (0, 0)).2 else if i < 528 then top else if i < 1040 then 1
  else if i < 1552 then top else 0

theorem witness_most_eq : witness.most = wMostF := by
  funext i
  simp only [Machine.most, witness, witnessVars, wMostF, List.getD_eq_getElem?_getD]
  have hl : witnessHead.length = 16 := rfl
  by_cases h : i < 16
  · rw [List.append_assoc, List.append_assoc, List.getElem?_append_left (by rw [hl]; exact h), if_pos h]
  · rw [List.append_assoc, List.append_assoc, List.getElem?_append_right (by rw [hl]; omega), if_neg h, hl]
    simp only [List.getElem?_append, List.length_replicate, List.getElem?_replicate]
    by_cases h2 : i < 528
    · rw [if_pos (by omega), if_pos (by omega), if_pos h2]; rfl
    · rw [if_neg (by omega), if_neg h2]
      by_cases h3 : i < 1040
      · rw [if_pos (by omega), if_pos (by omega), if_pos h3]; rfl
      · rw [if_neg (by omega), if_neg h3]
        by_cases h4 : i < 1552
        · rw [if_pos (by omega), if_pos h4]; rfl
        · rw [if_neg (by omega), if_neg h4]; rfl

theorem witness_ok : witness.ok = true := by
  have len : witness.vars.length = 1552 := by
    show (witnessHead ++ List.replicate 512 (0, top) ++ List.replicate 512 (0, 1) ++ List.replicate 512 (0, top)).length = 1552
    simp only [List.length_append, List.length_replicate]; rfl
  simp only [Machine.ok, len, witness_most_eq]
  decide +kernel

/-- **What the file does.** If the witness checker compiles to `file`, then run on Linux on the modelled
processor, `file` reads all of its input and prints what `witness.run` says, or prints nothing if a read fails. -/
theorem witness_correct (file input : List Byte) (made : witness.compile = some file) :
    AnswersWhenRun file input s!"{witness.run input}\n" :=
  compile_correct witness file input made

end X86.Count
