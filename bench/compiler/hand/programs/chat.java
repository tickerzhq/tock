import java.util.ArrayList;
import java.util.List;

final class Prog {
  record Message(long at, String who, String text) {}

  static final class Block {
    final String who;
    final long first;
    long last;
    String text;
    final String reply;
    Block(String who, long at, String text, String reply) { this.who = who; first = last = at; this.text = text; this.reply = reply; }
    String who() { return who; }
    long first() { return first; }
    long last() { return last; }
    String text() { return text; }
    String reply() { return reply; }
  }

  static List<Block> solve(List<Message> messages) {
    var blocks = new ArrayList<Block>();
    for (var m : messages) {
      String text = m.text, reply = null;
      if (text.startsWith("@")) {
        int space = text.indexOf(' ');
        if (space > 1) {
          reply = text.substring(1, space);
          text = text.substring(space + 1);
        }
      }
      var last = blocks.isEmpty() ? null : blocks.getLast();
      if (reply == null && last != null && last.who.equals(m.who) && m.at - last.last <= 5) {
        last.last = m.at;
        last.text += " / " + text;
      } else {
        blocks.add(new Block(m.who, m.at, text, reply));
      }
    }
    return blocks;
  }
}
