type bid = { who : string; amount : int }
type input = { reserve : int; bids : bid array }
type sale = { winner : string; pays : int }

let solve x =
  let last = Hashtbl.create 16 in
  Array.iteri (fun i bid -> Hashtbl.replace last bid.who i) x.bids;
  let best = ref None and second = ref x.reserve in
  Array.iteri
    (fun i bid ->
      if bid.amount >= x.reserve && Hashtbl.find last bid.who = i then
        match !best with
        | None -> best := Some bid
        | Some b when bid.amount > b.amount ->
            second := b.amount;
            best := Some bid
        | Some _ -> second := max !second bid.amount)
    x.bids;
  Option.map (fun b -> { winner = b.who; pays = !second }) !best
