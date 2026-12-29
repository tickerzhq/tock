function solve(balls::Vector{Int})
    size = length(balls)
    totals = Int[]
    i = 1
    total = 0
    for _ in 1:10
        strike = i <= size && balls[i] == 10
        spare = !strike && i + 1 <= size && balls[i] + balls[i+1] == 10
        n = strike || spare ? 3 : 2
        i + n - 1 > size && break
        for j in i:i+n-1
            total += balls[j]
        end
        push!(totals, total)
        i += strike ? 1 : 2
    end
    return totals
end
