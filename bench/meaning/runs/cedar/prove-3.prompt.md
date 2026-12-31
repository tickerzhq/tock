Here is a small language for programs over lists of whole numbers, defined in Lean 4 (version 4.33.1, core library only, no Mathlib, no imports):

```lean
def dots : List Char → Nat → Nat × List Char
  | '●' :: r, n => dots r (n + 1)
  | '○' :: r, n => dots r n
  | r, n => (n, r)

def number (cs : List Char) : Option Int × List Char :=
  let p : Bool × List Char :=
    match cs with
    | '-' :: r => (true, r)
    | r => (false, r)
  let isNum : Bool :=
    match p.2 with
    | '●' :: _ => true
    | '○' :: _ => true
    | _ => false
  if isNum then
    let d := dots p.2 0
    let v : Int := Int.ofNat d.1
    (some (if p.1 then -v else v), d.2)
  else
    (none, cs)

def arithOp (c : Char) : Option (Int → Int → Int) :=
  if c == '+' then some (fun x n => x + n)
  else if c == '-' then some (fun x n => x - n)
  else if c == '×' then some (fun x n => x * n)
  else if c == '÷' then some (fun x n => Int.fdiv x n)
  else if c == '%' then some (fun x n => Int.emod x n)
  else if c == '^' then some (fun x n => x ^ n.toNat)
  else none

def compOp (c : Char) : Option (Int → Int → Bool) :=
  if c == '>' then some (fun x n => decide (x > n))
  else if c == '<' then some (fun x n => decide (x < n))
  else if c == '=' then some (fun x n => decide (x = n))
  else if c == '≠' then some (fun x n => !(decide (x = n)))
  else if c == '≥' then some (fun x n => decide (x ≥ n))
  else if c == '≤' then some (fun x n => decide (x ≤ n))
  else none

partial def parseTest (cs : List Char) (f : Int → Int) : (Int → Bool) × List Char :=
  match cs with
  | [] => (fun _ => true, [])
  | c :: r =>
    let q := number r
    let n : Int := q.1.getD 0
    match arithOp c with
    | some g => parseTest q.2 (fun x => g (f x) n)
    | none =>
      match compOp c with
      | some p => (fun x => p (f x) n, q.2)
      | none => (fun _ => true, cs)

def position (i : Int) (len : Nat) : Nat :=
  if i < 0 then (Int.ofNat len + i).toNat else i.toNat

def slice (a b : Option Int) (xs : List Int) : List Int :=
  let len := xs.length
  let start := match a with
    | some i => position i len
    | none => 0
  let stop := match b with
    | some i => position i len
    | none => len
  (xs.take stop).drop start

def sortUp (xs : List Int) : List Int :=
  xs.mergeSort (fun a b => decide (a ≤ b))

partial def go (cs : List Char) (xs : List Int) : List Int :=
  match cs with
  | [] => xs
  | c :: r =>
    if c == '?' then
      let t := parseTest r (fun x => x)
      go t.2 (xs.filter t.1)
    else if c == '↑' then go r (sortUp xs)
    else if c == '↓' then go r (sortUp xs).reverse
    else if c == '⇄' then go r xs.reverse
    else if c == '∑' then go r [xs.foldl (fun a b => a + b) 0]
    else if c == '∏' then go r [xs.foldl (fun a b => a * b) 1]
    else if c == '#' then go r [Int.ofNat xs.length]
    else if c == '[' then
      let a := number r
      let r1 := match a.2 with
        | ':' :: t => t
        | t => t
      let b := number r1
      let r2 := match b.2 with
        | ']' :: t => t
        | t => t
      go r2 (slice a.1 b.1 xs)
    else
      match arithOp c with
      | some g =>
        let q := number r
        let n : Int := q.1.getD 0
        go q.2 (xs.map (fun x => g x n))
      | none => go r xs

def run (program : String) (list : List Int) : List Int :=
  go program.toList list

```

And these reference definitions:

```lean
def ref_inc (l : List Int) : List Int := l.map (· + 1)
def ref_dbl (l : List Int) : List Int := l.map (· * 2)
def ref_neg (l : List Int) : List Int := l.map (fun x => 0 - x)
def ref_sq (l : List Int) : List Int := l.map (fun x => x * x)
def ref_pos (l : List Int) : List Int := l.filter (fun x => decide (x > 0))
def ref_even (l : List Int) : List Int := l.filter (fun x => x % 2 == 0)
def ref_sort (l : List Int) : List Int := l.mergeSort (fun a b => decide (a ≤ b))
def ref_rev (l : List Int) : List Int := l.reverse
def ref_sum (l : List Int) : List Int := [l.foldl (· + ·) 0]
def ref_len (l : List Int) : List Int := [(l.length : Int)]
def ref_tail (l : List Int) : List Int := l.drop 1
def refQ1 (l : List Int) : List Int := ref_sum (ref_sq (l))
def refQ2 (l : List Int) : List Int := ref_sort (ref_neg (l))
def refQ3 (l : List Int) : List Int := ref_tail (ref_rev (l))
def refQ4 (l : List Int) : List Int := ref_len (ref_even (l))
def refQ5 (l : List Int) : List Int := ref_sum (ref_sq (ref_pos (l)))
def refQ6 (l : List Int) : List Int := ref_tail (ref_rev (ref_sort (l)))
def refQ7 (l : List Int) : List Int := ref_len (ref_pos (ref_neg (l)))
def refQ8 (l : List Int) : List Int := ref_rev (ref_inc (ref_dbl (l)))
def refQ9 (l : List Int) : List Int := ref_rev (ref_inc (ref_dbl (ref_even (l))))
def refQ10 (l : List Int) : List Int := ref_sum (ref_even (ref_inc (ref_sq (l))))
def refQ11 (l : List Int) : List Int := ref_sq (ref_tail (ref_sort (ref_neg (l))))
def refQ12 (l : List Int) : List Int := ref_sum (ref_sq (ref_inc (ref_pos (ref_tail (l)))))
```

Prove each of these theorems. Use exactly these names and statements.

```lean
theorem q1 : ∀ l : List Int, run "^●●∑" l = refQ1 l
theorem q2 : ∀ l : List Int, run "×-●↑" l = refQ2 l
theorem q3 : ∀ l : List Int, run "⇄[●:]" l = refQ3 l
theorem q4 : ∀ l : List Int, run "?%●●=○#" l = refQ4 l
theorem q5 : ∀ l : List Int, run "?>○^●●∑" l = refQ5 l
theorem q6 : ∀ l : List Int, run "↑⇄[●:]" l = refQ6 l
theorem q7 : ∀ l : List Int, run "×-●?>○#" l = refQ7 l
theorem q8 : ∀ l : List Int, run "⇄×●●+●" l = refQ8 l
theorem q9 : ∀ l : List Int, run "?%●●=○⇄×●●+●" l = refQ9 l
theorem q10 : ∀ l : List Int, run "+●?%●●=○+-●^●●+●∑" l = refQ10 l
theorem q11 : ∀ l : List Int, run "↑⇄[●:]^●●" l = refQ11 l
theorem q12 : ∀ l : List Int, run "[●:]?>○+●^●●∑" l = refQ12 l
```

Answer with one lean code block holding any lemmas you need and the 12 theorems with their proofs. Do not repeat the language or the reference definitions; they come before your block. No sorry, admit, axiom, #eval, macros or IO. If a theorem cannot be proved, leave it out.

Your last answer gave these errors from Lean. Fix them and answer again with the whole block.

```
the answer uses a word that is refused (sorry, admit, axiom, #eval, macros, IO, import)
```