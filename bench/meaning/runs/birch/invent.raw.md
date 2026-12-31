```lean
def dots : List Char → Nat × List Char
  | [] => (0, [])
  | c :: r =>
    if c == '•' then
      let p := dots r
      (p.1 + 1, p.2)
    else (0, c :: r)

def insertAsc (x : Int) : List Int → List Int
  | [] => [x]
  | y :: ys => if x ≤ y then x :: y :: ys else y :: insertAsc x ys

def sortAsc (l : List Int) : List Int :=
  l.foldr insertAsc []

def test (c : Char) (n : Nat) (x : Int) : Bool :=
  let k : Int := Int.ofNat n
  if c == '>' then decide (x > k)
  else if c == '<' then decide (x < k)
  else if c == '=' then x == k
  else if c == '%' then x % k == 0
  else true

def applyOp (c : Char) (n : Nat) (l : List Int) : List Int :=
  let k : Int := Int.ofNat n
  if c == '+' then l.map (fun x => x + k)
  else if c == '-' then
    (if n == 0 then l.map (fun x => -x) else l.map (fun x => x - k))
  else if c == '*' then l.map (fun x => x * k)
  else if c == '^' then l.map (fun x => x ^ n)
  else if c == '↗' then sortAsc l
  else if c == '↘' then (sortAsc l).reverse
  else if c == '⇄' then l.reverse
  else if c == '∑' then [l.foldl (fun a b => a + b) 0]
  else if c == '#' then [Int.ofNat l.length]
  else if c == '✂' then l.drop n
  else l

partial def go (p : List Char) (l : List Int) : List Int :=
  match p with
  | [] => l
  | c :: r =>
    if c == '?' then
      match r with
      | [] => l
      | d :: r2 =>
        if d == '!' then
          match r2 with
          | [] => l
          | e :: r3 =>
            let q := dots r3
            go q.2 (l.filter (fun x => !(test e q.1 x)))
        else
          let q := dots r2
          go q.2 (l.filter (fun x => test d q.1 x))
    else
      let q := dots r
      go q.2 (applyOp c q.1 l)

def run (program : String) (list : List Int) : List Int :=
  go program.toList list
```

```json
[
  "+•",
  "*••",
  "-",
  "?>",
  "?%••",
  "↗",
  "∑",
  "+•|^••",
  "*••|+•",
  "↗|⇄",
  "⇄|-",
  "?>|#",
  "✂•|∑",
  "↗|✂•",
  "?%••|∑"
]
```