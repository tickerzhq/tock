Each numbered item shows what some steps do to lists. The steps come from these:
  reverse: the list backwards
  sort: smallest to largest
  double: every number times two
  add one: every number plus one
  flip signs: every number times minus one
  drop the first: the list without its first number
  keep evens: only the even numbers
  keep positives: only the numbers above zero
  drop repeats: each number only the first time it comes
  add up: a list of one number, the sum

For each item, write the steps, in order.

(1)
  [3, -6, -1] -> [6, -12, -2]
  [9, -6, 6, 6] -> [18, -12, 12]
  [4, -3, 8] -> [8, -6, 16]
  [5, 1, 9, 0] -> [10, 2, 18, 0]

(2)
  [0, 2, 8, 9, 8, 2] -> [8, 9, 8, 2, 0]
  [0, -3, 1, 6, -4] -> [6, 1, -3, 0]
  [4, -2, -3] -> [-2, 4]
  [-1, 2, 5, 4, 6, -4] -> [6, 4, 5, 2, -1]

(3)
  [2, 5, 7, 4, 2, 9] -> [4, 10, 14, 8, 4, 18]
  [1, 3, 7] -> [2, 6, 14]
  [-2, 9, 6, 9, -5, -6] -> [18, 12, 18]
  [3, 7, 4] -> [6, 14, 8]

(4)
  [8, 0, 1] -> [8]
  [-6, 8, -5, -2, 1, 1] -> [8]
  [0, -6, -6, -4, 2] -> [2]
  [8, 4, -5, 6, -4, 9] -> [8, 4, 6]

(5)
  [0, 7, 7, 0, 9, -5] -> [5]
  [-6, 6, 2, -4] -> [6, 4]
  [-3, 4, 6, 9] -> [3]
  [3, 9, 5, 2, 1] -> []

(6)
  [-1, -2, -2, -6, 9, 5] -> [5, 9, -6, -2, -1]
  [-3, -3, -5, 6, 9, 4] -> [4, 9, 6, -5, -3]
  [9, 6, -2] -> [-2, 6, 9]
  [9, -3, -2] -> [-2, -3, 9]
  [0, -5, -6, 4, -6] -> [4, -6, -5, 0]

(7)
  [2, -6, -2, 2, 8, 6] -> [16]
  [-2, 1, -5] -> [-3]
  [7, -4, 1] -> [7]
  [3, 8, 8, 8, -1, 6] -> [38]

(8)
  [0, 0, 3, -2, 0, 8] -> [2, 0, 0, 0, -3, -8]
  [5, 0, 4, 6, -5] -> [5, 0, -4, -5, -6]
  [3, -4, -6, 1, 9] -> [6, 4, -1, -3, -9]
  [1, -2, -2, 6] -> [2, 2, -1, -6]

(9)
  [1, 8, -2, 6, -4, 8] -> [-4, -2, 1, 6, 8]
  [6, -2, 5] -> [-2, 5, 6]
  [6, 3, 5, -2] -> [-2, 3, 5, 6]
  [-4, 8, 2, 5] -> [-4, 2, 5, 8]

(10)
  [8, 3, -5] -> [8]
  [7, -4, -1, 2, -2, 1] -> [-4, 2, -2]
  [5, 4, 8] -> [4, 8]
  [8, -6, -6, 2, -3] -> [8, -6, 2]

End with one JSON object from each number to its list of steps, like {"1": ["sort", "double"]}.