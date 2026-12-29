const std = @import("std");

pub const Cost = struct { by: []const u8, amount: i64, shared: ?[]const []const u8 };
pub const In = struct { people: []const []const u8, costs: []const Cost };
pub const Payment = struct { payer: []const u8, payee: []const u8, cents: i64 };

fn byName(_: void, a: []const u8, b: []const u8) bool {
    return std.mem.lessThan(u8, a, b);
}

pub fn solve(arena: std.mem.Allocator, x: *const In) ![]const Payment {
    var balance: std.StringHashMapUnmanaged(i64) = .empty;
    for (x.people) |name| try balance.put(arena, name, 0);
    for (x.costs) |cost| {
        const shared = cost.shared orelse x.people;
        const n: i64 = @intCast(shared.len);
        const each = @divTrunc(cost.amount, n);
        const extra = @rem(cost.amount, n);
        balance.getPtr(cost.by).?.* += cost.amount;
        for (shared, 0..) |name, i| balance.getPtr(name).?.* -= each + @intFromBool(i < extra);
    }
    const names = try arena.dupe([]const u8, x.people);
    std.mem.sort([]const u8, names, {}, byName);
    var payments: std.ArrayList(Payment) = .empty;
    while (true) {
        var payer: ?[]const u8 = null;
        var payee: ?[]const u8 = null;
        var owes: i64 = 0;
        var owed: i64 = 0;
        for (names) |name| {
            const b = balance.get(name).?;
            if (b < owes) {
                payer = name;
                owes = b;
            }
            if (b > owed) {
                payee = name;
                owed = b;
            }
        }
        if (payer == null or payee == null) return payments.items;
        const cents = @min(-owes, owed);
        try balance.put(arena, payer.?, owes + cents);
        try balance.put(arena, payee.?, owed - cents);
        try payments.append(arena, .{ .payer = payer.?, .payee = payee.?, .cents = cents });
    }
}
