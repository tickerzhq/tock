const std = @import("std");

pub const Message = struct { at: i64, who: []const u8, text: []const u8 };
pub const In = []const Message;
pub const Block = struct { who: []const u8, first: i64, last: i64, text: []const u8, reply: ?[]const u8 };

pub fn solve(arena: std.mem.Allocator, x: *const In) ![]const Block {
    var blocks: std.ArrayList(Block) = .empty;
    for (x.*) |m| {
        var text = m.text;
        var reply: ?[]const u8 = null;
        if (std.mem.startsWith(u8, text, "@")) {
            if (std.mem.findScalar(u8, text, ' ')) |space| {
                if (space > 1) {
                    reply = text[1..space];
                    text = text[space + 1 ..];
                }
            }
        }
        if (reply == null and blocks.items.len > 0) {
            const last = &blocks.items[blocks.items.len - 1];
            if (std.mem.eql(u8, last.who, m.who) and m.at - last.last <= 5) {
                last.last = m.at;
                last.text = try std.mem.concat(arena, u8, &.{ last.text, " / ", text });
                continue;
            }
        }
        try blocks.append(arena, .{ .who = m.who, .first = m.at, .last = m.at, .text = text, .reply = reply });
    }
    return blocks.items;
}
