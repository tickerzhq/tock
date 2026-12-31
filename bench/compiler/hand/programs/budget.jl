struct Cost
    by::String
    amount::Int
    shared::Union{Vector{String},Nothing}
end

struct In
    people::Vector{String}
    costs::Vector{Cost}
end

struct Payment
    payer::String
    payee::String
    cents::Int
end

function solve(x::In)
    balance = Dict(name => 0 for name in x.people)
    for cost in x.costs
        shared = something(cost.shared, x.people)
        each, extra = divrem(cost.amount, length(shared))
        balance[cost.by] += cost.amount
        for (i, name) in enumerate(shared)
            balance[name] -= each + (i <= extra)
        end
    end
    names = sort(x.people)
    payments = Payment[]
    while true
        payer = payee = 0
        owes = owed = 0
        for (i, name) in enumerate(names)
            b = balance[name]
            if b < owes
                payer = i
                owes = b
            end
            if b > owed
                payee = i
                owed = b
            end
        end
        if payer == 0 || payee == 0
            return payments
        end
        cents = min(-owes, owed)
        balance[names[payer]] = owes + cents
        balance[names[payee]] = owed - cents
        push!(payments, Payment(names[payer], names[payee], cents))
    end
end
