def solve(messages)
  blocks = []
  messages.each do |at, who, text|
    reply = nil
    if text.start_with?("@")
      space = text.index(" ")
      if space && space > 1
        reply = text[1...space]
        text = text[(space + 1)..]
      end
    end
    last = blocks.last
    if reply.nil? && last && last["who"] == who && at - last["to"] <= 5
      last["to"] = at
      last["text"] += " / " + text
    else
      blocks << { "who" => who, "from" => at, "to" => at, "text" => text, "reply" => reply }
    end
  end
  blocks
end
