return function(messages)
  local blocks = {}
  for _, m in ipairs(messages) do
    local at, who, text = m[1], m[2], m[3]
    local reply
    if text:sub(1, 1) == "@" then
      local space = text:find(" ", 1, true)
      if space and space > 2 then
        reply = text:sub(2, space - 1)
        text = text:sub(space + 1)
      end
    end
    local last = blocks[#blocks]
    if not reply and last and last.who == who and at - last.to <= 5 then
      last.to = at
      last.text = last.text .. " / " .. text
    else
      blocks[#blocks + 1] = { who = who, from = at, to = at, text = text, reply = reply }
    end
  end
  return blocks
end
