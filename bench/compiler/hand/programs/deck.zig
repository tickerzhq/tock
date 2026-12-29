const std = @import("std");

pub const In = struct { cards: []const i64, steps: []const []const u8 };

pub fn solve(arena: std.mem.Allocator, x: *const In) ![]const i64 {
    var cards = try arena.dupe(i64, x.cards);
    for (x.steps) |step| {
        const what, const arg = std.mem.cutScalar(u8, step, ' ') orelse .{ step, "" };
        const size = cards.len;
        if (std.mem.eql(u8, what, "cut")) {
            const n = try std.fmt.parseInt(i64, arg, 10);
            const at: usize = @intCast(if (n < 0) @as(i64, @intCast(size)) + n else n);
            cards = try std.mem.concat(arena, i64, &.{ cards[at..], cards[0..at] });
        } else if (std.mem.eql(u8, what, "deal")) {
            const n = try std.fmt.parseInt(usize, arg, 10);
            var out: std.ArrayList(i64) = .empty;
            for (0..@min(n, size)) |pile| {
                var i = pile + (size - 1 - pile) / n * n;
                while (true) : (i -= n) {
                    try out.append(arena, cards[i]);
                    if (i < n) break;
                }
            }
            cards = out.items;
        } else if (std.mem.eql(u8, what, "flip")) {
            std.mem.reverse(i64, cards);
        } else if (std.mem.eql(u8, what, "burn")) {
            if (size > 0) cards = cards[1..];
        } else {
            const half = (size + 1) / 2;
            var out: std.ArrayList(i64) = .empty;
            for (0..half) |i| {
                try out.append(arena, cards[i]);
                if (half + i < size) try out.append(arena, cards[half + i]);
            }
            cards = out.items;
        }
    }
    return cards;
}
