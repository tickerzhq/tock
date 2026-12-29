const std = @import("std");

pub const In = []const i64;

pub fn solve(arena: std.mem.Allocator, x: *const In) ![]const i64 {
    const balls = x.*;
    var totals: std.ArrayList(i64) = .empty;
    var i: usize = 0;
    var total: i64 = 0;
    for (0..10) |_| {
        const strike = i < balls.len and balls[i] == 10;
        const spare = !strike and i + 1 < balls.len and balls[i] + balls[i + 1] == 10;
        const n: usize = if (strike or spare) 3 else 2;
        if (i + n > balls.len) break;
        for (balls[i..][0..n]) |b| total += b;
        try totals.append(arena, total);
        i += if (strike) 1 else 2;
    }
    return totals.items;
}
