const std = @import("std");

pub const Event = struct { at: i64, what: []const u8, car: []const u8 };
pub const In = struct { places: i64, events: []const Event };
pub const Out = struct { earned: i64, refused: i64, inside: []const []const u8 };
const Parked = struct { car: []const u8, since: i64 };

pub fn solve(arena: std.mem.Allocator, x: *const In) !Out {
    var inside: std.ArrayList(Parked) = .empty;
    var earned: i64 = 0;
    var refused: i64 = 0;
    for (x.events) |e| {
        const found = for (inside.items, 0..) |p, i| {
            if (std.mem.eql(u8, p.car, e.car)) break i;
        } else null;
        if (std.mem.eql(u8, e.what, "in")) {
            if (found != null or inside.items.len >= x.places) {
                refused += 1;
            } else {
                try inside.append(arena, .{ .car = e.car, .since = e.at });
            }
        } else if (found) |i| {
            const stay = e.at - inside.items[i].since;
            if (stay > 15) earned += @min(12, 2 * @divTrunc(stay + 59, 60));
            _ = inside.orderedRemove(i);
        }
    }
    const cars = try arena.alloc([]const u8, inside.items.len);
    for (cars, inside.items) |*car, p| car.* = p.car;
    return .{ .earned = earned, .refused = refused, .inside = cars };
}
