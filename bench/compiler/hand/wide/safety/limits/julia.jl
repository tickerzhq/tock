function main(n)
    i = 0
    while n == 0
        i += 1
    end
    println(n + 1)
end
main(parse(Int, ARGS[1]))
