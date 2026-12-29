# main <in.txt> <repeats> <untimed repeats>, writes rows.txt and ns.txt. Making the inputs is not timed.
include("prog.jl")

mutable struct Reader
    const lines::Vector{SubString{String}}
    at::Int
end
text(r) = (r.at += 1; String(r.lines[r.at]))
num(r) = parse(Int, text(r))
list(one, r) = [one(r) for _ in 1:num(r)]
dict(one, r) = Dict(text(r) => one(r) for _ in 1:num(r))
opt(one, r) = num(r) == 1 ? one(r) : nothing
put(io, x::Union{Int,AbstractString}) = println(io, x)
#GLUE
function pass(xs, sink)
    GC.gc(false) # what making the inputs left behind is not the program's to clean up
    t = time_ns()
    for x in xs
        sink[] = solve(x)
    end
    return time_ns() - t
end

function main(path, reps, warm)
    whole = split(read(path, String), '\n')
    all() = list(read_in, Reader(whole, 0))
    raw = all()
    open("rows.txt", "w") do io
        put(io, length(raw))
        foreach(x -> write_out(io, solve(x)), raw)
    end
    ns = UInt64(0)
    sink = Ref{Any}()
    for k in 1:reps+warm
        t = pass(all(), sink)
        k > warm && (ns += t)
    end
    write("ns.txt", string(Int(ns), "\n"))
end

main(ARGS[1], parse(Int, ARGS[2]), parse(Int, ARGS[3]))
