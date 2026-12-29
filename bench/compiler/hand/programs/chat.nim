import std/[options, strutils]

type
  Message = object
    at: int
    who, text: string
  In = seq[Message]
  Block = object
    who: string
    first, last: int
    text: string
    reply: Option[string]

func solve(messages: In): seq[Block] =
  for m in messages:
    var start = 0
    var reply = none(string)
    if m.text.startsWith('@'):
      let space = m.text.find(' ')
      if space > 1:
        reply = some(m.text[1 ..< space])
        start = space + 1
    if reply.isNone and result.len > 0 and result[^1].who == m.who and m.at - result[^1].last <= 5:
      result[^1].last = m.at
      result[^1].text.add " / "
      result[^1].text.add m.text
    else:
      result.add Block(who: m.who, first: m.at, last: m.at, text: m.text[start .. ^1], reply: reply)
