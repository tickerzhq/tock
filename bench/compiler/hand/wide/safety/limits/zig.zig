const std = @import("std");
pub fn main(init: std.process.Init) !void {
    const args = try init.minimal.args.toSlice(init.arena.allocator());
    const n = try std.fmt.parseInt(i64, args[1], 10);
    var i: i64 = 0;
    while (n == 0) {
        i +%= 1;
        std.mem.doNotOptimizeAway(i);
    }
    std.debug.print("{d}\n", .{n + 1});
}
