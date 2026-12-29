def solve(patients)
  seen = Array.new(patients.size, false)
  visits = []
  now = 0
  while visits.size < patients.size
    pick = nil
    top = 0
    after = nil
    patients.each_with_index do |(_, arrives, urgency), i|
      next if seen[i]
      if arrives > now
        after = arrives if after.nil? || arrives < after
        next
      end
      level = urgency + (now - arrives) / 10
      if pick.nil? || level > top || (level == top && arrives < patients[pick][1])
        pick = i
        top = level
      end
    end
    if pick.nil?
      now = after
      next
    end
    seen[pick] = true
    visits << [patients[pick][0], now]
    now += patients[pick][3]
  end
  visits
end
