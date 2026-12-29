struct Patient
    name::String
    arrives::Int
    urgency::Int
    needs::Int
end

struct Visit
    name::String
    at::Int
end

function solve(patients::Vector{Patient})
    seen = fill(false, length(patients))
    visits = Visit[]
    now = 0
    while length(visits) < length(patients)
        pick = top = 0
        next = -1
        for (i, p) in enumerate(patients)
            seen[i] && continue
            if p.arrives > now
                if next < 0 || p.arrives < next
                    next = p.arrives
                end
                continue
            end
            level = p.urgency + div(now - p.arrives, 10)
            if pick == 0 || level > top || (level == top && p.arrives < patients[pick].arrives)
                pick = i
                top = level
            end
        end
        if pick == 0
            now = next
            continue
        end
        seen[pick] = true
        push!(visits, Visit(patients[pick].name, now))
        now += patients[pick].needs
    end
    return visits
end
