struct In
    debt::Int
    percent::Int
    pay::Int
    extra::Dict{String,Int}
end

struct Plan
    years::Int
    interest::Int
    last::Int
end

function solve(x::In)
    extra = Dict{Int,Int}()
    last_extra = 0
    for (text, amount) in x.extra
        year = parse(Int, text)
        extra[year] = amount
        last_extra = max(last_extra, year)
    end
    debt = x.debt
    years = interest = last = 0
    while debt > 0
        before = debt
        years += 1
        added = div(debt * x.percent * 2 + 100, 200)
        interest += added
        debt += added
        last = min(debt, x.pay + get(extra, years, 0))
        debt -= last
        if debt >= before && last_extra <= years
            return nothing
        end
    end
    return Plan(years, interest, last)
end
