#include <optional>
#include <string>
#include <string_view>
#include <vector>

struct Message { long at; std::string who, text; };
using In = std::vector<Message>;
struct Block { std::string_view who; long first, last; std::string text; std::optional<std::string_view> reply; };

std::vector<Block> solve(const In &messages) {
  std::vector<Block> blocks;
  for (const auto &m : messages) {
    std::string_view text = m.text;
    std::optional<std::string_view> reply;
    if (text.starts_with('@')) {
      size_t space = text.find(' ');
      if (space != text.npos && space > 1) {
        reply = text.substr(1, space - 1);
        text.remove_prefix(space + 1);
      }
    }
    if (!reply && !blocks.empty() && blocks.back().who == m.who && m.at - blocks.back().last <= 5) {
      Block &last = blocks.back();
      last.last = m.at;
      last.text += " / ";
      last.text += text;
    } else {
      blocks.push_back({m.who, m.at, m.at, std::string(text), reply});
    }
  }
  return blocks;
}
