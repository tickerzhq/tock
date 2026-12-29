@fieldwise_init
struct In(Copyable):
    var coins: Dict[String, Int]
    var pay: Int


@fieldwise_init
struct Coin(ImplicitlyCopyable):
    var value: Int
    var have: Int


@fieldwise_init
struct Best(Copyable):
    var n: Int
    var counts: List[Int]


@fieldwise_init
struct Used(ImplicitlyCopyable):
    var value: Int
    var count: Int


def by_value(a: Coin, b: Coin) -> Bool:
    return a.value > b.value


def search(coins: List[Coin], i: Int, left: Int, n: Int, mut used: List[Int], mut best: Best):
    if best.n >= 0 and n >= best.n:
        return
    if left == 0:
        best.n = n
        best.counts = used.copy()
        return
    if i == len(coins):
        return
    var coin = coins[i]
    for k in range(min(coin.have, left // coin.value), -1, -1):
        used[i] = k
        search(coins, i + 1, left - k * coin.value, n + k, used, best)


def solve(x: In) raises -> Optional[List[Used]]:
    var coins = List[Coin]()
    for c in x.coins.items():
        coins.append(Coin(Int(c.key), c.value))
    sort(coins, by_value)
    var used = List[Int](length=len(coins), fill=0)
    var best = Best(-1, [])
    search(coins, 0, x.pay, 0, used, best)
    if best.n < 0:
        return None
    var out = List[Used]()
    for i in range(len(coins)):
        if best.counts[i] > 0:
            out.append(Used(coins[i].value, best.counts[i]))
    return out^
