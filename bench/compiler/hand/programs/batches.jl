struct Move
    what::String
    n::Int
    price::Int
end

struct Lot
    n::Int
    price::Int
end

struct Out
    profit::Int
    missed::Int
    left::Vector{Lot}
end

function solve(moves::Vector{Move})
    stock = Lot[]
    head = 1
    held = profit = missed = 0
    for m in moves
        left = m.n
        if m.what == "buy"
            push!(stock, Lot(m.n, m.price))
            held += m.n
        elseif m.what == "sell"
            if held < m.n
                missed += 1
                continue
            end
            held -= m.n
            while left > 0
                lot = stock[head]
                take = min(left, lot.n)
                profit += take * (m.price - lot.price)
                stock[head] = Lot(lot.n - take, lot.price)
                left -= take
                if take == lot.n
                    head += 1
                end
            end
        else
            while left > 0 && length(stock) >= head
                lot = stock[end]
                take = min(left, lot.n)
                profit -= take * lot.price
                stock[end] = Lot(lot.n - take, lot.price)
                left -= take
                held -= take
                if take == lot.n
                    pop!(stock)
                end
            end
        end
    end
    return Out(profit, missed, stock[head:end])
end
