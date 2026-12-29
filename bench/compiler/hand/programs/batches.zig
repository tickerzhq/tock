const std = @import("std");

pub const Move = struct { what: []const u8, n: i64, price: i64 };
pub const In = []const Move;
pub const Lot = struct { n: i64, price: i64 };
pub const Out = struct { profit: i64, missed: i64, left: []const Lot };

pub fn solve(arena: std.mem.Allocator, x: *const In) !Out {
    var stock: std.ArrayList(Lot) = .empty;
    var head: usize = 0;
    var held: i64 = 0;
    var profit: i64 = 0;
    var missed: i64 = 0;
    for (x.*) |m| {
        var left = m.n;
        if (std.mem.eql(u8, m.what, "buy")) {
            try stock.append(arena, .{ .n = m.n, .price = m.price });
            held += m.n;
        } else if (std.mem.eql(u8, m.what, "sell")) {
            if (held < m.n) {
                missed += 1;
                continue;
            }
            held -= m.n;
            while (left > 0) {
                const lot = &stock.items[head];
                const take = @min(left, lot.n);
                profit += take * (m.price - lot.price);
                lot.n -= take;
                left -= take;
                if (lot.n == 0) head += 1;
            }
        } else {
            while (left > 0 and stock.items.len > head) {
                const lot = &stock.items[stock.items.len - 1];
                const take = @min(left, lot.n);
                profit -= take * lot.price;
                lot.n -= take;
                left -= take;
                held -= take;
                if (lot.n == 0) _ = stock.pop();
            }
        }
    }
    return .{ .profit = profit, .missed = missed, .left = stock.items[head..] };
}
