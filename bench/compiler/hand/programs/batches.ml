type move = { what : string; n : int; price : int }
type lot = { n : int; price : int }
type out = { profit : int; missed : int; left : lot list }

let solve (moves : move array) =
  let stock = Dynarray.create () in
  let head = ref 0 and held = ref 0 and profit = ref 0 and missed = ref 0 in
  Array.iter
    (fun (m : move) ->
      let left = ref m.n in
      match m.what with
      | "buy" ->
          Dynarray.add_last stock { n = m.n; price = m.price };
          held := !held + m.n
      | "sell" when !held < m.n -> incr missed
      | "sell" ->
          held := !held - m.n;
          while !left > 0 do
            let lot = Dynarray.get stock !head in
            let take = min !left lot.n in
            profit := !profit + (take * (m.price - lot.price));
            left := !left - take;
            if take = lot.n then incr head
            else Dynarray.set stock !head { lot with n = lot.n - take }
          done
      | _ ->
          while !left > 0 && Dynarray.length stock > !head do
            let lot = Dynarray.pop_last stock in
            let take = min !left lot.n in
            profit := !profit - (take * lot.price);
            left := !left - take;
            held := !held - take;
            if take < lot.n then Dynarray.add_last stock { lot with n = lot.n - take }
          done)
    moves;
  let left = List.init (Dynarray.length stock - !head) (fun i -> Dynarray.get stock (!head + i)) in
  { profit = !profit; missed = !missed; left }
