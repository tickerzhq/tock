struct Event
    at::Int
    what::String
    car::String
end

struct In
    places::Int
    events::Vector{Event}
end

struct Out
    earned::Int
    refused::Int
    inside::Vector{String}
end

struct Parked
    car::String
    since::Int
end

function solve(x::In)
    inside = Parked[]
    earned = refused = 0
    for e in x.events
        i = findfirst(p -> p.car == e.car, inside)
        if e.what == "in"
            if i !== nothing || length(inside) >= x.places
                refused += 1
            else
                push!(inside, Parked(e.car, e.at))
            end
        elseif i !== nothing
            stay = e.at - inside[i].since
            if stay > 15
                earned += min(12, 2 * div(stay + 59, 60))
            end
            deleteat!(inside, i)
        end
    end
    return Out(earned, refused, [p.car for p in inside])
end
