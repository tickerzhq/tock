const std = @import("std");

pub const Cell = struct { r: i64, c: i64 };
pub const In = struct { rows: []const []const u8, start: Cell, goal: Cell };
const Spot = struct { r: i64, c: i64, moves: i64, wait: bool };

const jumps = [8][2]i64{ .{ 1, 2 }, .{ 2, 1 }, .{ -1, 2 }, .{ -2, 1 }, .{ 1, -2 }, .{ 2, -1 }, .{ -1, -2 }, .{ -2, -1 } };

pub fn solve(arena: std.mem.Allocator, x: *const In) !i64 {
    if (x.start.r == x.goal.r and x.start.c == x.goal.c) return 0;
    const h = x.rows.len;
    const w = x.rows[0].len;
    const seen = try arena.alloc([]bool, h);
    for (seen) |*row| {
        row.* = try arena.alloc(bool, w);
        @memset(row.*, false);
    }
    seen[@intCast(x.start.r)][@intCast(x.start.c)] = true;
    var queue: std.ArrayList(Spot) = .empty;
    try queue.append(arena, .{ .r = x.start.r, .c = x.start.c, .moves = 0, .wait = false });
    var head: usize = 0;
    while (head < queue.items.len) : (head += 1) {
        const s = queue.items[head];
        if (s.wait) {
            try queue.append(arena, .{ .r = s.r, .c = s.c, .moves = s.moves + 1, .wait = false });
            continue;
        }
        for (jumps) |jump| {
            const r = s.r + jump[0];
            const c = s.c + jump[1];
            if (r < 0 or r >= h or c < 0 or c >= w) continue;
            const y: usize = @intCast(r);
            const z: usize = @intCast(c);
            if (seen[y][z]) continue;
            const cell = x.rows[y][z];
            if (cell == '#') continue;
            if (r == x.goal.r and c == x.goal.c) return s.moves + 1;
            seen[y][z] = true;
            try queue.append(arena, .{ .r = r, .c = c, .moves = s.moves + 1, .wait = cell == '~' });
        }
    }
    return -1;
}
