```lean
def bars : List Char → Int → Int × List Char
  | [], n => (n, [])
  | c :: r, n =>
    if c == '|' then bars r (n + 1)
    else if c == '.' then bars r n
    else (n, c :: r)

def number (cs : List Char) : Int × List Char :=
  match cs with
  | [] => (0, [])
  | c :: r =>
    if c == '-' then
      let p := bars r 0
      (-p.1, p.2)
    else bars (c :: r) 0

def isArith (c : Char) : Bool :=
  c == '+' || c == '-' || c == '*' || c == '^' || c == '%' || c == '/'

def applyOp (c : Char) (n : Int) (x : Int) : Int :=
  if c == '+' then x + n
  else if c == '-' then (if n == 0 then -x else x - n)
  else if c == '*' then x * n
  else if c == '^' then x ^ n.toNat
  else if c == '%' then Int.emod x n
  else if c == '/' then Int.fdiv x n
  else x

def testOp (c : Char) (x : Int) (n : Int) : Bool :=
  if c == '>' then decide (x > n)
  else if c == '<' then decide (x < n)
  else if c == '=' then x == n
  else if c == '≠' then x != n
  else if c == '≥' then decide (x ≥ n)
  else if c == '≤' then decide (x ≤ n)
  else true

partial def cond (cs : List Char) (f : Int → Int) : (Int → Bool) × List Char :=
  match cs with
  | [] => (fun _ => true, [])
  | c :: r =>
    let p := number r
    if isArith c then cond p.2 (fun x => applyOp c p.1 (f x))
    else (fun x => testOp c (f x) p.1, p.2)

def foldOp (c : Char) (l : List Int) : List Int :=
  if c == '+' then [l.foldl (fun a b => a + b) 0]
  else if c == '*' then [l.foldl (fun a b => a * b) 1]
  else
    match l with
    | [] => []
    | h :: t =>
      if c == '>' then [t.foldl (fun a b => if a < b then b else a) h]
      else if c == '<' then [t.foldl (fun a b => if b < a then b else a) h]
      else h :: t

partial def go (cs : List Char) (l : List Int) : List Int :=
  match cs with
  | [] => l
  | '(' :: o :: ')' :: r => go r (foldOp o l)
  | c :: r =>
    if c == '#' then go r [(l.length : Int)]
    else if c == '↑' then go r (l.mergeSort (fun a b => decide (a ≤ b)))
    else if c == '↓' then go r (l.mergeSort (fun a b => decide (b ≤ a)))
    else if c == '⇄' then go r l.reverse
    else if c == '»' then
      let p := number r
      go p.2 (l.drop p.1.toNat)
    else if c == '«' then
      let p := number r
      go p.2 (l.take p.1.toNat)
    else if c == '?' then
      let p := cond r (fun x => x)
      go p.2 (l.filter p.1)
    else if isArith c then
      let p := number r
      go p.2 (l.map (applyOp c p.1))
    else go r l

def run (program : String) (list : List Int) : List Int :=
  go program.toList list
```

```json
[
  "+|",
  "*||",
  "*-|",
  "?>.",
  "?%||=.",
  "↑",
  "(+)",
  "+|;^||",
  "*||;+|",
  "↓",
  "⇄;*-|",
  "?>.;#",
  "»|;(+)",
  "↑;»|",
  "?%||=.;(+)"
]
```