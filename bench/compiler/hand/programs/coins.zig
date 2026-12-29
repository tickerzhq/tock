const std = @import("std");

pub const In = struct { coins: std.StringHashMap(i64), pay: i64 };
const Coin = struct { value: i64, have: i64 };
const Best = struct { n: i64, counts: []i64 };
pub const Used = struct { value: i64, count: i64 };

fn search(coins: []const Coin, i: usize, left: i64, n: i64, used: []i64, best: *Best) void {
    if (best.n >= 0 and n >= best.n) return;
    if (left == 0) {
        best.n = n;
        @memcpy(best.counts, used);
        return;
    }
    if (i == coins.len) return;
    const c = coins[i];
    var k = @min(c.have, @divTrunc(left, c.value));
    while (k >= 0) : (k -= 1) {
        used[i] = k;
        search(coins, i + 1, left - k * c.value, n + k, used, best);
    }
}

fn byValue(_: void, a: Coin, b: Coin) bool {
    return a.value > b.value;
}

pub fn solve(arena: std.mem.Allocator, x: *const In) !?[]const Used {
    var coins: std.ArrayList(Coin) = .empty;
    var entries = x.coins.iterator();
    while (entries.next()) |e| try coins.append(arena, .{ .value = try std.fmt.parseInt(i64, e.key_ptr.*, 10), .have = e.value_ptr.* });
    std.mem.sort(Coin, coins.items, {}, byValue);
    const used = try arena.alloc(i64, coins.items.len);
    @memset(used, 0);
    var best: Best = .{ .n = -1, .counts = try arena.alloc(i64, coins.items.len) };
    search(coins.items, 0, x.pay, 0, used, &best);
    if (best.n < 0) return null;
    var out: std.ArrayList(Used) = .empty;
    for (coins.items, best.counts) |coin, count| {
        if (count > 0) try out.append(arena, .{ .value = coin.value, .count = count });
    }
    return out.items;
}
