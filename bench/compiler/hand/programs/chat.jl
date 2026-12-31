struct Message
    at::Int
    who::String
    text::String
end

mutable struct Block
    const who::String
    const first::Int
    last::Int
    text::String
    const reply::Union{String,Nothing}
end

function solve(messages::Vector{Message})
    blocks = Block[]
    for m in messages
        text = m.text
        reply = nothing
        if startswith(text, '@')
            space = findfirst(' ', text)
            if space !== nothing && space > 2
                reply = text[2:prevind(text, space)]
                text = text[space+1:end]
            end
        end
        if reply === nothing && !isempty(blocks) && blocks[end].who == m.who && m.at - blocks[end].last <= 5
            blocks[end].last = m.at
            blocks[end].text *= " / " * text
        else
            push!(blocks, Block(m.who, m.at, m.at, text, reply))
        end
    end
    return blocks
end
