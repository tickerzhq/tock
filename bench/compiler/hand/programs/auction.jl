struct Bid
    who::String
    amount::Int
end

struct In
    reserve::Int
    bids::Vector{Bid}
end

struct Sale
    winner::String
    pays::Int
end

function solve(x::In)
    last = Dict{String,Int}()
    for (i, bid) in enumerate(x.bids)
        last[bid.who] = i
    end
    best = 0
    second = x.reserve
    for (i, bid) in enumerate(x.bids)
        if bid.amount < x.reserve || last[bid.who] != i
            continue
        end
        if best == 0
            best = i
        elseif bid.amount > x.bids[best].amount
            second = x.bids[best].amount
            best = i
        else
            second = max(second, bid.amount)
        end
    end
    return best == 0 ? nothing : Sale(x.bids[best].who, second)
end
