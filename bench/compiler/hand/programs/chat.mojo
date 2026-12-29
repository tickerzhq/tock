@fieldwise_init
struct Message(Copyable):
    var at: Int
    var who: String
    var text: String


@fieldwise_init
struct Block(Copyable):
    var who: String
    var first: Int
    var last: Int
    var text: String
    var reply: Optional[String]


def solve(messages: List[Message]) raises -> List[Block]:
    var blocks = List[Block]()
    for m in messages:
        var start = 0
        var reply: Optional[String] = None
        if m.text.startswith("@"):
            var space = m.text.find(" ")
            if space and space.value() > 1:
                reply = String(m.text[byte=1 : space.value()])
                start = space.value() + 1
        var n = len(blocks)
        if not reply and n > 0 and blocks[n - 1].who == m.who and m.at - blocks[n - 1].last <= 5:
            blocks[n - 1].last = m.at
            blocks[n - 1].text += " / "
            blocks[n - 1].text += m.text
        else:
            blocks.append(Block(m.who, m.at, m.at, String(m.text[byte=start:]), reply^))
    return blocks^
