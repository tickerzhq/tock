# frozen_string_literal: true
# main <in.txt> <repeats> <untimed repeats>, writes rows.txt and ns.txt. Making the inputs is not timed.
require_relative "prog"

def text = $lines[($at += 1) - 1].dup
def num = $lines[($at += 1) - 1].to_i
def put(x) = $out << x.to_s << "\n"
#GLUE

def all
  $at = 0
  Array.new(num) { read_in }
end

path, reps, warm = ARGV[0], ARGV[1].to_i, ARGV[2].to_i
$lines = File.read(path).split("\n", -1)
$out = +""
raw = all
put raw.size
raw.each { |x| write_out(solve(x)) }
File.write("rows.txt", $out)
ns = 0
(reps + warm).times do |k|
  xs = all
  GC.start(full_mark: false) # what making the inputs left behind is not the program's to clean up
  t = Process.clock_gettime(Process::CLOCK_MONOTONIC, :nanosecond)
  xs.each { |x| solve(x) }
  ns += Process.clock_gettime(Process::CLOCK_MONOTONIC, :nanosecond) - t if k >= warm
end
File.write("ns.txt", "#{ns}\n")
