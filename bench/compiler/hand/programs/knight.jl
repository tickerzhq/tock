struct Cell
    r::Int
    c::Int
end

struct In
    rows::Vector{String}
    start::Cell
    goal::Cell
end

struct Spot
    r::Int
    c::Int
    moves::Int
    wait::Bool
end

const JUMPS = ((1, 2), (2, 1), (-1, 2), (-2, 1), (1, -2), (2, -1), (-1, -2), (-2, -1))

function solve(x::In)
    x.start == x.goal && return 0
    h = length(x.rows)
    w = ncodeunits(x.rows[1])
    seen = fill(false, w, h)
    seen[x.start.c+1, x.start.r+1] = true
    queue = [Spot(x.start.r, x.start.c, 0, false)]
    for s in queue
        if s.wait
            push!(queue, Spot(s.r, s.c, s.moves + 1, false))
            continue
        end
        for (dr, dc) in JUMPS
            y = s.r + dr
            z = s.c + dc
            if !(0 <= y < h && 0 <= z < w) || seen[z+1, y+1]
                continue
            end
            cell = codeunit(x.rows[y+1], z + 1)
            cell == UInt8('#') && continue
            y == x.goal.r && z == x.goal.c && return s.moves + 1
            seen[z+1, y+1] = true
            push!(queue, Spot(y, z, s.moves + 1, cell == UInt8('~')))
        end
    end
    return -1
end
