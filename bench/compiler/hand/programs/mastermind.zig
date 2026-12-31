const std = @import("std");

pub const Guess = struct { letters: []const u8, black: i64, white: i64 };
pub const In = struct { colors: []const u8, guesses: []const Guess };
pub const Out = struct { left: i64, first: ?[]const u8 };

fn fits(letters: []const u8, secret: [3]u8, turn: *const Guess) bool {
    const guess = turn.letters[0..3];
    var exact: i64 = 0;
    for (guess, secret) |g, s| exact += @intFromBool(g == s);
    if (exact != turn.black) return false;
    var shared: i64 = 0;
    for (letters) |c| {
        var g: i64 = 0;
        var s: i64 = 0;
        for (guess, secret) |a, b| {
            g += @intFromBool(a == c);
            s += @intFromBool(b == c);
        }
        shared += @min(g, s);
    }
    return shared - exact == turn.white;
}

pub fn solve(arena: std.mem.Allocator, x: *const In) !Out {
    const letters = try arena.dupe(u8, x.colors);
    std.mem.sort(u8, letters, {}, std.sort.asc(u8));
    var out: Out = .{ .left = 0, .first = null };
    for (letters) |a| {
        for (letters) |b| {
            for (letters) |c| {
                const secret = [3]u8{ a, b, c };
                const ok = for (x.guesses) |*g| {
                    if (!fits(letters, secret, g)) break false;
                } else true;
                if (!ok) continue;
                out.left += 1;
                if (out.first == null) out.first = try arena.dupe(u8, &secret);
            }
        }
    }
    return out;
}
