def solve(messages):
    blocks = []
    for at, who, text in messages:
        reply = None
        if text.startswith("@"):
            space = text.find(" ")
            if space > 1:
                reply = text[1:space]
                text = text[space + 1 :]
        last = blocks[-1] if blocks else None
        if reply is None and last and last["who"] == who and at - last["to"] <= 5:
            last["to"] = at
            last["text"] += " / " + text
        else:
            blocks.append({"who": who, "from": at, "to": at, "text": text, "reply": reply})
    return blocks
