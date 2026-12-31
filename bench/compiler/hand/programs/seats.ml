type input = { seats : int; votes : (string * int) list; bar : int }
type party = { name : string; votes : int; mutable won : int }
type won = { name : string; seats : int }

let solve (x : input) =
  let all = List.fold_left (fun sum (_, n) -> sum + n) 0 x.votes in
  let parties =
    List.filter (fun (_, n) -> n * 100 >= x.bar * all) x.votes
    |> List.sort (fun (a, _) (b, _) -> String.compare a b)
    |> List.map (fun (name, votes) -> { name; votes; won = 0 })
  in
  match parties with
  | [] -> []
  | first :: rest ->
      let better best p =
        let a = p.votes * (best.won + 1) and b = best.votes * (p.won + 1) in
        if a > b || (a = b && p.votes > best.votes) then p else best
      in
      for _ = 1 to x.seats do
        let best = List.fold_left better first rest in
        best.won <- best.won + 1
      done;
      List.filter (fun p -> p.won > 0) parties
      |> List.map (fun (p : party) -> { name = p.name; seats = p.won })
      |> List.sort (fun a b ->
             if a.seats <> b.seats then Int.compare b.seats a.seats else String.compare a.name b.name)
