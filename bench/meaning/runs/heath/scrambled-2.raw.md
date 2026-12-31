Reading each example program as one word, I get this vocabulary:

- ⢞: count positives
- ⡧: sort descending
- ⡕: keep evens
- ⡦: sum of evens
- ⢻: reverse and negate
- ⢐: negate
- ⠢: double
- ⢞⣻: sort ascending
- ⡧⢞: sum without the first element
- ⢐⢅: sort ascending, then drop the first
- ⢅⡕: add 1
- ⡦⠪: 2x+1
- ⠍⠢: sum
- ⢐⠍: (x+1)²
- ⢻⠢: keep positives

The examples don't show how words combine. I assumed they run left to right and that the longest matching word is read first.

Programs 3 and 12 are null because both need to drop the first element on its own, and I found no way to build that from these words.

```json
["⢅⡕⢐⢐⠍⠍⠢", "⢐⢞⣻", null, "⡕⢐⠍⢞", "⢻⠢⢅⡕⢐⢐⠍⠍⠢", "⢐⢐⢅⢐", "⢐⢞", "⢻⢐⡦⠪", "⡕⢻⢐⡦⠪", "⢅⡕⢐⢐⠍⢅⡕⡦", "⢐⢐⢅⢅⡕⢐⢐⠍", null]
```