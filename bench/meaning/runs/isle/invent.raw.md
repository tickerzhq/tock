```lean
def insertSorted (x : Int) : List Int → List Int
  | [] => [x]
  | y :: ys => if x ≤ y then x :: y :: ys else y :: insertSorted x ys

def sortUp : List Int → List Int
  | [] => []
  | x :: xs => insertSorted x (sortUp xs)

def total : List Int → Int
  | [] => 0
  | x :: xs => x + total xs

def step (c : Char) (l : List Int) : List Int :=
  if c = '+' then l.map (fun x => x + 1)
  else if c = '×' then l.map (fun x => x * 2)
  else if c = '~' then l.map (fun x => -x)
  else if c = '^' then l.map (fun x => x * x)
  else if c = '>' then l.filter (fun x => decide (x > 0))
  else if c = '%' then l.filter (fun x => decide (x % 2 = 0))
  else if c = '↗' then sortUp l
  else if c = '⇄' then l.reverse
  else if c = '✂' then l.drop 1
  else if c = '∑' then [total l]
  else if c = '#' then [Int.ofNat l.length]
  else l

def runChars : List Char → List Int → List Int
  | [], l => l
  | c :: cs, l => runChars cs (step c l)

def run (program : String) (list : List Int) : List Int :=
  runChars program.toList list
```

```json
["+", "×", "~", ">", "%", "↗", "∑", "+^", "×+", "↗⇄", "⇄~", ">#", "✂∑", "↗✂", "%∑"]
```