import std/[algorithm, options, strutils, tables]

type
  In = object
    coins: Table[string, int]
    pay: int
  Coin = object
    value, have: int
  Best = object
    n: int
    counts: seq[int]
  Used = object
    value, count: int

func search(coins: seq[Coin], i, left, n: int, used: var seq[int], best: var Best) =
  if best.n >= 0 and n >= best.n: return
  if left == 0:
    best.n = n
    best.counts = used
    return
  if i == coins.len: return
  let coin = coins[i]
  for k in countdown(min(coin.have, left div coin.value), 0):
    used[i] = k
    search(coins, i + 1, left - k * coin.value, n + k, used, best)

func solve(x: In): Option[seq[Used]] =
  var coins: seq[Coin]
  for value, have in x.coins: coins.add Coin(value: parseInt(value), have: have)
  coins.sort(func (a, b: Coin): int = cmp(b.value, a.value))
  var used = newSeq[int](coins.len)
  var best = Best(n: -1)
  search(coins, 0, x.pay, 0, used, best)
  if best.n < 0: return none(seq[Used])
  var paid: seq[Used]
  for i, count in best.counts:
    if count > 0: paid.add Used(value: coins[i].value, count: count)
  some(paid)
