const std = @import("std");

pub const Bid = struct { who: []const u8, amount: i64 };
pub const In = struct { reserve: i64, bids: []const Bid };
pub const Sale = struct { winner: []const u8, pays: i64 };

pub fn solve(arena: std.mem.Allocator, x: *const In) !?Sale {
    var last: std.StringHashMapUnmanaged(usize) = .empty;
    for (x.bids, 0..) |bid, i| try last.put(arena, bid.who, i);
    var best: ?Bid = null;
    var second = x.reserve;
    for (x.bids, 0..) |bid, i| {
        if (bid.amount < x.reserve or last.get(bid.who).? != i) continue;
        if (best) |b| {
            if (bid.amount > b.amount) {
                second = b.amount;
                best = bid;
            } else {
                second = @max(second, bid.amount);
            }
        } else {
            best = bid;
        }
    }
    const b = best orelse return null;
    return .{ .winner = b.who, .pays = second };
}
