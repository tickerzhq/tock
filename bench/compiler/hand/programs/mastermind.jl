struct Guess
    letters::String
    black::Int
    white::Int
end

struct In
    colors::String
    guesses::Vector{Guess}
end

struct Out
    left::Int
    first::Union{String,Nothing}
end

function fits(letters, secret, turn)
    guess = codeunits(turn.letters)
    exact = 0
    for i in 1:3
        exact += guess[i] == secret[i]
    end
    exact == turn.black || return false
    shared = 0
    for c in letters
        g = s = 0
        for i in 1:3
            g += guess[i] == c
            s += secret[i] == c
        end
        shared += min(g, s)
    end
    return shared - exact == turn.white
end

function solve(x::In)
    letters = sort!(collect(codeunits(x.colors)))
    left = 0
    first = nothing
    for a in letters, b in letters, c in letters
        secret = (a, b, c)
        all(turn -> fits(letters, secret, turn), x.guesses) || continue
        left += 1
        if first === nothing
            first = String([a, b, c])
        end
    end
    return Out(left, first)
end
