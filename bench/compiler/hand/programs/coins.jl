struct In
    coins::Dict{String,Int}
    pay::Int
end

struct Coin
    value::Int
    have::Int
end

mutable struct Best
    n::Int
    counts::Vector{Int}
end

struct Used
    value::Int
    count::Int
end

function search!(best, used, coins, i, left, n)
    best.n >= 0 && n >= best.n && return
    if left == 0
        best.n = n
        best.counts = copy(used)
        return
    end
    i > length(coins) && return
    coin = coins[i]
    for k in min(coin.have, div(left, coin.value)):-1:0
        used[i] = k
        search!(best, used, coins, i + 1, left - k * coin.value, n + k)
    end
end

function solve(x::In)
    coins = [Coin(parse(Int, value), have) for (value, have) in x.coins]
    sort!(coins; by=c -> c.value, rev=true)
    best = Best(-1, Int[])
    search!(best, zeros(Int, length(coins)), coins, 1, x.pay, 0)
    best.n < 0 && return nothing
    return [Used(coin.value, count) for (coin, count) in zip(coins, best.counts) if count > 0]
end
