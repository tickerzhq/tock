const std = @import("std");

pub const Link = struct { a: []const u8, b: []const u8, minutes: i64 };
pub const In = struct { links: []const Link, start: []const u8, off: []const []const u8 };
pub const Reached = struct { name: []const u8, at: i64 };
pub const Out = struct { times: []const Reached, missed: []const []const u8 };
const Times = std.StringHashMapUnmanaged(i64);

fn contains(names: []const []const u8, name: []const u8) bool {
    for (names) |n| if (std.mem.eql(u8, n, name)) return true;
    return false;
}

fn pass(arena: std.mem.Allocator, times: *Times, x: *const In, from: []const u8, to: []const u8, minutes: i64) !bool {
    const at = times.get(from) orelse return false;
    if (!std.mem.eql(u8, from, x.start) and contains(x.off, from)) return false;
    const known = try times.getOrPut(arena, to);
    if (known.found_existing and known.value_ptr.* <= at + minutes) return false;
    known.value_ptr.* = at + minutes;
    return true;
}

fn byTime(_: void, p: Reached, q: Reached) bool {
    return if (p.at != q.at) p.at < q.at else std.mem.lessThan(u8, p.name, q.name);
}

fn byName(_: void, a: []const u8, b: []const u8) bool {
    return std.mem.lessThan(u8, a, b);
}

pub fn solve(arena: std.mem.Allocator, x: *const In) !Out {
    var times: Times = .empty;
    try times.put(arena, x.start, 0);
    var changed = true;
    while (changed) {
        changed = false;
        for (x.links) |l| {
            if (try pass(arena, &times, x, l.a, l.b, l.minutes)) changed = true;
            if (try pass(arena, &times, x, l.b, l.a, l.minutes)) changed = true;
        }
    }
    var missed: std.ArrayList([]const u8) = .empty;
    for (x.links) |l| {
        for ([_][]const u8{ l.a, l.b }) |name| {
            if (!times.contains(name) and !contains(missed.items, name)) try missed.append(arena, name);
        }
    }
    var reached: std.ArrayList(Reached) = .empty;
    var entries = times.iterator();
    while (entries.next()) |e| try reached.append(arena, .{ .name = e.key_ptr.*, .at = e.value_ptr.* });
    std.mem.sort(Reached, reached.items, {}, byTime);
    std.mem.sort([]const u8, missed.items, {}, byName);
    return .{ .times = reached.items, .missed = missed.items };
}
