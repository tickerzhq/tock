Here is a small language for programs over lists of whole numbers, defined in Lean 4 (version 4.33.1, core library only, no Mathlib, no imports):

```lean
def insertAsc (x : Int) : List Int → List Int
  | [] => [x]
  | y :: ys => if x ≤ y then x :: y :: ys else y :: insertAsc x ys

def sortAsc : List Int → List Int
  | [] => []
  | x :: xs => insertAsc x (sortAsc xs)

def total : List Int → Int
  | [] => 0
  | x :: xs => x + total xs

def dropFirst : List Int → List Int
  | [] => []
  | _ :: xs => xs

def step (c : Char) (l : List Int) : List Int :=
  if c = '+' then l.map (fun x => x + 1)
  else if c = '*' then l.map (fun x => x * 2)
  else if c = '~' then l.map (fun x => -x)
  else if c = '^' then l.map (fun x => x * x)
  else if c = '>' then l.filter (fun x => decide (0 < x))
  else if c = '%' then l.filter (fun x => decide (x % 2 = 0))
  else if c = '/' then sortAsc l
  else if c = '@' then l.reverse
  else if c = '!' then dropFirst l
  else if c = '$' then [total l]
  else if c = '#' then [Int.ofNat l.length]
  else l

def runChars : List Char → List Int → List Int
  | [], l => l
  | c :: cs, l => runChars cs (step c l)

def run (program : String) (list : List Int) : List Int :=
  runChars program.toList list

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
theorem q1 : ∀ l : List Int, run "^$" l = refQ1 l
theorem q2 : ∀ l : List Int, run "~/" l = refQ2 l
theorem q3 : ∀ l : List Int, run "@!" l = refQ3 l
theorem q4 : ∀ l : List Int, run "%#" l = refQ4 l
theorem q5 : ∀ l : List Int, run ">^$" l = refQ5 l
theorem q6 : ∀ l : List Int, run "/@!" l = refQ6 l
theorem q7 : ∀ l : List Int, run "~>#" l = refQ7 l
theorem q8 : ∀ l : List Int, run "@*+" l = refQ8 l
theorem q9 : ∀ l : List Int, run "%@*+" l = refQ9 l
theorem q10 : ∀ l : List Int, run "^+%$" l = refQ10 l
theorem q11 : ∀ l : List Int, run "/@!^" l = refQ11 l
theorem q12 : ∀ l : List Int, run "!>+^$" l = refQ12 l
```

Answer with one lean code block holding any lemmas you need and the 12 theorems with their proofs. Do not repeat the language or the reference definitions; they come before your block. No sorry, admit, axiom, #eval, macros or IO. If a theorem cannot be proved, leave it out.