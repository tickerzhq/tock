class Message(val at: Long, val who: String, val text: String)
class Block(val who: String, val first: Long, var last: Long, var text: String, val reply: String?)

fun solve(messages: List<Message>): List<Block> {
  val blocks = ArrayList<Block>()
  for (m in messages) {
    var text = m.text
    var reply: String? = null
    if (text.startsWith('@')) {
      val space = text.indexOf(' ')
      if (space > 1) {
        reply = text.substring(1, space)
        text = text.substring(space + 1)
      }
    }
    val last = blocks.lastOrNull()
    if (reply == null && last != null && last.who == m.who && m.at - last.last <= 5) {
      last.last = m.at
      last.text += " / $text"
    } else {
      blocks.add(Block(m.who, m.at, m.at, text, reply))
    }
  }
  return blocks
}
