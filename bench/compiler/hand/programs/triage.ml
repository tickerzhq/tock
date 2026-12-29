type patient = { name : string; arrives : int; urgency : int; needs : int }
type visit = { name : string; at : int }

let solve (patients : patient array) =
  let size = Array.length patients in
  let seen = Array.make size false in
  let rec go now visits left =
    if left = 0 then List.rev visits
    else begin
      let pick = ref (-1) and top = ref 0 and next = ref max_int in
      for i = 0 to size - 1 do
        if not seen.(i) then
          let p = patients.(i) in
          if p.arrives > now then next := min !next p.arrives
          else
            let level = p.urgency + ((now - p.arrives) / 10) in
            if !pick < 0 || level > !top || (level = !top && p.arrives < patients.(!pick).arrives) then begin
              pick := i;
              top := level
            end
      done;
      if !pick < 0 then go !next visits left
      else begin
        seen.(!pick) <- true;
        let p = patients.(!pick) in
        go (now + p.needs) ({ name = p.name; at = now } :: visits) (left - 1)
      end
    end
  in
  go 0 [] size
