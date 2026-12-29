struct In
    seats::Int
    votes::Dict{String,Int}
    bar::Int
end

mutable struct Party
    const name::String
    const votes::Int
    seats::Int
end

struct Won
    name::String
    seats::Int
end

function solve(x::In)
    all = sum(values(x.votes); init=0)
    parties = Party[]
    for (name, n) in x.votes
        n * 100 >= x.bar * all && push!(parties, Party(name, n, 0))
    end
    won = Won[]
    isempty(parties) && return won
    sort!(parties; by=p -> p.name)
    for _ in 1:x.seats
        best = parties[1]
        for party in parties
            a = party.votes * (best.seats + 1)
            b = best.votes * (party.seats + 1)
            if a > b || (a == b && party.votes > best.votes)
                best = party
            end
        end
        best.seats += 1
    end
    for party in parties
        party.seats > 0 && push!(won, Won(party.name, party.seats))
    end
    return sort!(won; lt=(a, b) -> a.seats != b.seats ? a.seats > b.seats : a.name < b.name)
end
