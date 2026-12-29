static class Prog {
  public record Message(long At, string Who, string Text);
  public class Block(string who, long at, string text, string? reply) {
    public readonly string Who = who;
    public readonly long First = at;
    public long Last = at;
    public string Text = text;
    public readonly string? Reply = reply;
  }

  public static List<Block> Solve(List<Message> messages) {
    var blocks = new List<Block>();
    foreach (var m in messages) {
      string text = m.Text;
      string? reply = null;
      if (text.StartsWith('@')) {
        int space = text.IndexOf(' ');
        if (space > 1) {
          reply = text[1..space];
          text = text[(space + 1)..];
        }
      }
      var last = blocks.Count > 0 ? blocks[^1] : null;
      if (reply is null && last is not null && last.Who == m.Who && m.At - last.Last <= 5) {
        last.Last = m.At;
        last.Text += " / " + text;
      } else {
        blocks.Add(new(m.Who, m.At, text, reply));
      }
    }
    return blocks;
  }
}
