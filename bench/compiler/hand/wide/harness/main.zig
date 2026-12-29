// main <in.txt> <repeats> <untimed repeats>, writes rows.txt and ns.txt. Making the inputs is not timed.
const std = @import("std");
const prog = @import("prog.zig");
const Allocator = std.mem.Allocator;

var lines: std.mem.SplitIterator(u8, .scalar) = undefined;
var a: Allocator = undefined;
var out: std.ArrayList(u8) = .empty;
fn text() []const u8 {
    return lines.next().?;
}
fn num() i64 {
    return std.fmt.parseInt(i64, text(), 10) catch unreachable;
}
fn put(gpa: Allocator, x: i64) !void {
    try out.print(gpa, "{d}\n", .{x});
}
fn puts(gpa: Allocator, s: []const u8) !void {
    try out.appendSlice(gpa, s);
    try out.append(gpa, '\n');
}
//GLUE

pub fn main(init: std.process.Init) !void {
    const io = init.io;
    const gpa = init.gpa;
    const args = try init.minimal.args.toSlice(init.arena.allocator());
    const dir = std.Io.Dir.cwd();
    const whole = try dir.readFileAlloc(io, args[1], gpa, .unlimited);
    defer gpa.free(whole);
    const reps = try std.fmt.parseInt(i64, args[2], 10);
    const warm = try std.fmt.parseInt(i64, args[3], 10);
    var inputs: std.heap.ArenaAllocator = .init(gpa);
    defer inputs.deinit();
    var run: std.heap.ArenaAllocator = .init(gpa);
    defer run.deinit();
    defer out.deinit(gpa);
    var ns: i96 = 0;
    var k: i64 = -1;
    while (k < reps + warm) : (k += 1) {
        _ = inputs.reset(.retain_capacity);
        a = inputs.allocator();
        lines = std.mem.splitScalar(u8, try a.dupe(u8, whole), '\n');
        const xs = try a.alloc(prog.In, @intCast(num()));
        for (xs) |*x| x.* = try read_in();
        if (k < 0) {
            try put(gpa, @intCast(xs.len));
            for (xs) |*x| {
                try write_out(gpa, try prog.solve(run.allocator(), x));
                _ = run.reset(.retain_capacity);
            }
            try dir.writeFile(io, .{ .sub_path = "rows.txt", .data = out.items });
            out.clearRetainingCapacity();
            continue;
        }
        const t = std.Io.Clock.awake.now(io);
        for (xs) |*x| {
            std.mem.doNotOptimizeAway(try prog.solve(run.allocator(), x));
            _ = run.reset(.retain_capacity);
        }
        if (k >= warm) ns += t.durationTo(std.Io.Clock.awake.now(io)).nanoseconds;
    }
    try put(gpa, @intCast(ns));
    try dir.writeFile(io, .{ .sub_path = "ns.txt", .data = out.items });
}
