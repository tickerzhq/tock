struct In
    cards::Vector{Int}
    steps::Vector{String}
end

function solve(x::In)
    cards = copy(x.cards)
    for step in x.steps
        size = length(cards)
        if startswith(step, "cut ")
            n = parse(Int, SubString(step, 5))
            circshift!(cards, -n)
        elseif startswith(step, "deal ")
            n = parse(Int, SubString(step, 6))
            out = Int[]
            for pile in 1:min(n, size)
                for i in pile+div(size - pile, n)*n:-n:1
                    push!(out, cards[i])
                end
            end
            cards = out
        elseif step == "flip"
            reverse!(cards)
        elseif step == "burn"
            size > 0 && popfirst!(cards)
        else
            half = div(size + 1, 2)
            out = Int[]
            for i in 1:half
                push!(out, cards[i])
                half + i <= size && push!(out, cards[half+i])
            end
            cards = out
        end
    end
    return cards
end
