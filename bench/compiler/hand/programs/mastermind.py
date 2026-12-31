def fits(letters, secret, turn):
    guess, black, white = turn
    exact = 0
    for a, b in zip(guess, secret):
        if a == b:
            exact += 1
    if exact != black:
        return False
    shared = 0
    for c in letters:
        shared += min(guess.count(c), secret.count(c))
    return shared - exact == white


def solve(x):
    letters = sorted(x["colors"])
    guesses = x["guesses"]
    left = 0
    first = None
    for a in letters:
        for b in letters:
            for c in letters:
                secret = a + b + c
                for turn in guesses:
                    if not fits(letters, secret, turn):
                        break
                else:
                    left += 1
                    if first is None:
                        first = secret
    return {"left": left, "first": first}
