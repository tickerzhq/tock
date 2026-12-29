struct Message { let at: Int, who: String, text: String }
typealias In = [Message]
struct Block { let who: String, first: Int; var last: Int, text: String; let reply: String? }

func solve(_ messages: In) -> [Block] {
  var blocks: [Block] = []
  for m in messages {
    var text = m.text[...]
    var reply: String?
    if text.utf8.first == UInt8(ascii: "@"), let space = text.utf8.firstIndex(of: UInt8(ascii: " ")) {
      let name = text[text.index(after: text.startIndex)..<space]
      if !name.isEmpty {
        reply = String(name)
        text = text[text.index(after: space)...]
      }
    }
    let n = blocks.count - 1
    if reply == nil && n >= 0 && blocks[n].who == m.who && m.at - blocks[n].last <= 5 {
      blocks[n].last = m.at
      blocks[n].text += " / "
      blocks[n].text += text
    } else {
      blocks.append(Block(who: m.who, first: m.at, last: m.at, text: String(text), reply: reply))
    }
  }
  return blocks
}
