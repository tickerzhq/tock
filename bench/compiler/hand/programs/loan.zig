const std = @import("std");

pub const In = struct { debt: i64, percent: i64, pay: i64, extra: std.StringHashMap(i64) };
pub const Plan = struct { years: i64, interest: i64, last: i64 };

pub fn solve(arena: std.mem.Allocator, x: *const In) !?Plan {
    var extra: std.AutoHashMapUnmanaged(i64, i64) = .empty;
    var last_extra: i64 = 0;
    var entries = x.extra.iterator();
    while (entries.next()) |e| {
        const year = try std.fmt.parseInt(i64, e.key_ptr.*, 10);
        try extra.put(arena, year, e.value_ptr.*);
        last_extra = @max(last_extra, year);
    }
    var debt = x.debt;
    var plan: Plan = .{ .years = 0, .interest = 0, .last = 0 };
    while (debt > 0) {
        const before = debt;
        plan.years += 1;
        const added = @divTrunc(debt * x.percent * 2 + 100, 200);
        plan.interest += added;
        debt += added;
        plan.last = @min(debt, x.pay + (extra.get(plan.years) orelse 0));
        debt -= plan.last;
        if (debt >= before and last_extra <= plan.years) return null;
    }
    return plan;
}
