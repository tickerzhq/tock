```lean
def insertSorted (x : Int) : List Int → List Int
  | [] => [x]
  | y :: ys => if x ≤ y then x :: y :: ys else y :: insertSorted x ys

def sortAsc : List Int → List Int
  | [] => []
  | x :: xs => insertSorted x (sortAsc xs)

def exec : List Char → List Int → List Int
  | [], l => l
  | '?' :: '>' :: cs, l => exec cs (l.filter (fun x => decide (x > 0)))
  | '?' :: '<' :: cs, l => exec cs (l.filter (fun x => decide (x < 0)))
  | '?' :: '%' :: cs, l => exec cs (l.filter (fun x => x % 2 == 0))
  | '+' :: cs, l => exec cs (l.map (fun x => x + 1))
  | '*' :: cs, l => exec cs (l.map (fun x => x * 2))
  | '-' :: cs, l => exec cs (l.map (fun x => 0 - x))
  | '□' :: cs, l => exec cs (l.map (fun x => x * x))
  | '↗' :: cs, l => exec cs (sortAsc l)
  | '⇄' :: cs, l => exec cs l.reverse
  | '←' :: cs, l => exec cs (l.drop 1)
  | '∑' :: cs, l => exec cs [l.foldl (fun a b => a + b) 0]
  | '#' :: cs, l => exec cs [Int.ofNat l.length]
  | _ :: cs, l => exec cs l

def run (program : String) (list : List Int) : List Int :=
  exec program.toList list
```

```json
["+", "*", "-", "?>", "?%", "↗", "∑", "+□", "*+", "↗⇄", "⇄-", "?>#", "←∑", "↗←", "?%∑"]
```