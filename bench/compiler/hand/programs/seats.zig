const std = @import("std");

pub const In = struct { seats: i64, votes: std.StringHashMap(i64), bar: i64 };
const Party = struct { name: []const u8, votes: i64, seats: i64 };
pub const Won = struct { name: []const u8, seats: i64 };

fn byName(_: void, a: Party, b: Party) bool {
    return std.mem.lessThan(u8, a.name, b.name);
}

fn bySeats(_: void, a: Won, b: Won) bool {
    return if (a.seats != b.seats) a.seats > b.seats else std.mem.lessThan(u8, a.name, b.name);
}

pub fn solve(arena: std.mem.Allocator, x: *const In) ![]const Won {
    var all: i64 = 0;
    var counts = x.votes.valueIterator();
    while (counts.next()) |n| all += n.*;
    var parties: std.ArrayList(Party) = .empty;
    var votes = x.votes.iterator();
    while (votes.next()) |v| {
        const n = v.value_ptr.*;
        if (n * 100 >= x.bar * all) try parties.append(arena, .{ .name = v.key_ptr.*, .votes = n, .seats = 0 });
    }
    if (parties.items.len == 0) return &.{};
    std.mem.sort(Party, parties.items, {}, byName);
    for (0..@intCast(x.seats)) |_| {
        var best = &parties.items[0];
        for (parties.items[1..]) |*p| {
            const l = p.votes * (best.seats + 1);
            const r = best.votes * (p.seats + 1);
            if (l > r or (l == r and p.votes > best.votes)) best = p;
        }
        best.seats += 1;
    }
    var out: std.ArrayList(Won) = .empty;
    for (parties.items) |p| {
        if (p.seats > 0) try out.append(arena, .{ .name = p.name, .seats = p.seats });
    }
    std.mem.sort(Won, out.items, {}, bySeats);
    return out.items;
}
