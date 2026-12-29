const std = @import("std");

pub const Patient = struct { name: []const u8, arrives: i64, urgency: i64, needs: i64 };
pub const In = []const Patient;
pub const Visit = struct { name: []const u8, at: i64 };

pub fn solve(arena: std.mem.Allocator, x: *const In) ![]const Visit {
    const patients = x.*;
    const seen = try arena.alloc(bool, patients.len);
    @memset(seen, false);
    var visits: std.ArrayList(Visit) = .empty;
    var now: i64 = 0;
    while (visits.items.len < patients.len) {
        var pick: ?usize = null;
        var top: i64 = 0;
        var next: ?i64 = null;
        for (patients, seen, 0..) |*p, done, i| {
            if (done) continue;
            if (p.arrives > now) {
                if (next == null or p.arrives < next.?) next = p.arrives;
                continue;
            }
            const level = p.urgency + @divTrunc(now - p.arrives, 10);
            if (pick == null or level > top or (level == top and p.arrives < patients[pick.?].arrives)) {
                pick = i;
                top = level;
            }
        }
        const i = pick orelse {
            now = next.?;
            continue;
        };
        seen[i] = true;
        try visits.append(arena, .{ .name = patients[i].name, .at = now });
        now += patients[i].needs;
    }
    return visits.items;
}
