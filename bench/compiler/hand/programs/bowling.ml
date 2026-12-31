let solve balls =
  let size = Array.length balls in
  let rec go frame i total totals =
    if frame = 10 then List.rev totals
    else
      let strike = i < size && balls.(i) = 10 in
      let spare = (not strike) && i + 1 < size && balls.(i) + balls.(i + 1) = 10 in
      let n = if strike || spare then 3 else 2 in
      if i + n > size then List.rev totals
      else
        let total = ref total in
        for j = i to i + n - 1 do
          total := !total + balls.(j)
        done;
        go (frame + 1) (i + if strike then 1 else 2) !total (!total :: totals)
  in
  go 0 0 0 []
