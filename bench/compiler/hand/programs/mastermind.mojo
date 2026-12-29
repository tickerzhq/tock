@fieldwise_init
struct Guess(Copyable):
    var letters: String
    var black: Int
    var white: Int


@fieldwise_init
struct In(Copyable):
    var colors: String
    var guesses: List[Guess]


@fieldwise_init
struct Out(Copyable):
    var left: Int
    var first: Optional[String]


def fits(letters: List[Byte], a: Byte, b: Byte, c: Byte, turn: Guess) -> Bool:
    var guess = turn.letters.as_bytes()
    var x = guess[0]
    var y = guess[1]
    var z = guess[2]
    var exact = Int(x == a) + Int(y == b) + Int(z == c)
    if exact != turn.black:
        return False
    var shared = 0
    for l in letters:
        var g = Int(x == l) + Int(y == l) + Int(z == l)
        var s = Int(a == l) + Int(b == l) + Int(c == l)
        shared += min(g, s)
    return shared - exact == turn.white


def fits_all(letters: List[Byte], a: Byte, b: Byte, c: Byte, guesses: List[Guess]) -> Bool:
    for g in guesses:
        if not fits(letters, a, b, c, g):
            return False
    return True


def solve(x: In) raises -> Out:
    var letters = List(x.colors.as_bytes())
    sort(letters)
    var out = Out(0, None)
    for a in letters:
        for b in letters:
            for c in letters:
                if not fits_all(letters, a, b, c, x.guesses):
                    continue
                out.left += 1
                if not out.first:
                    out.first = chr(Int(a)) + chr(Int(b)) + chr(Int(c))
    return out^
