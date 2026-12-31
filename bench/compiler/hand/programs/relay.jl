struct Link
    a::String
    b::String
    minutes::Int
end

struct In
    links::Vector{Link}
    start::String
    off::Vector{String}
end

struct Reached
    name::String
    at::Int
end

struct Out
    times::Vector{Reached}
    missed::Vector{String}
end

function pass!(times, x, a, b, minutes)
    at = get(times, a, -1)
    if at < 0 || (a != x.start && a in x.off)
        return false
    end
    known = get(times, b, -1)
    if 0 <= known <= at + minutes
        return false
    end
    times[b] = at + minutes
    return true
end

function solve(x::In)
    times = Dict(x.start => 0)
    changed = true
    while changed
        changed = false
        for l in x.links
            changed |= pass!(times, x, l.a, l.b, l.minutes)
            changed |= pass!(times, x, l.b, l.a, l.minutes)
        end
    end
    missed = String[]
    for l in x.links, name in (l.a, l.b)
        if !haskey(times, name) && !(name in missed)
            push!(missed, name)
        end
    end
    reached = [Reached(name, at) for (name, at) in times]
    sort!(reached; lt=(p, q) -> p.at != q.at ? p.at < q.at : p.name < q.name)
    return Out(reached, sort!(missed))
end
