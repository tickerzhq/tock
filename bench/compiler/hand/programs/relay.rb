def pass(times, off, a, b, minutes)
  at = times[a]
  return false if at.nil? || off.include?(a)
  at += minutes
  known = times[b]
  return false if known && known <= at
  times[b] = at
  true
end

def solve(x)
  links = x["links"]
  start = x["start"]
  off = x["off"] - [start]
  times = { start => 0 }
  changed = true
  while changed
    changed = false
    links.each do |a, b, minutes|
      changed = true if pass(times, off, a, b, minutes)
      changed = true if pass(times, off, b, a, minutes)
    end
  end
  missed = []
  links.each do |a, b|
    missed << a unless times.key?(a) || missed.include?(a)
    missed << b unless times.key?(b) || missed.include?(b)
  end
  { "times" => times.sort_by { |name, at| [at, name] }, "missed" => missed.sort }
end
