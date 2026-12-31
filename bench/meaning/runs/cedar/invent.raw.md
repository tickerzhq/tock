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

```json
[
  "+●",
  "×●●",
  "×-●",
  "?>○",
  "?%●●=○",
  "↑",
  "∑",
  "+●^●●",
  "×●●+●",
  "↑⇄",
  "⇄×-●",
  "?>○#",
  "[●:]∑",
  "↑[●:]",
  "?%●●=○∑"
]
```