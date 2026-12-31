type input = { debt : int; percent : int; pay : int; extra : (string * int) list }
type plan = { years : int; interest : int; last : int }

let solve x =
  let extra = Hashtbl.create 16 in
  List.iter (fun (text, amount) -> Hashtbl.replace extra (int_of_string text) amount) x.extra;
  let last_extra = Hashtbl.fold (fun year _ last -> max year last) extra 0 in
  let rec go debt years interest last =
    if debt <= 0 then Some { years; interest; last }
    else
      let years = years + 1 in
      let added = ((debt * x.percent * 2) + 100) / 200 in
      let more = Option.value (Hashtbl.find_opt extra years) ~default:0 in
      let last = min (debt + added) (x.pay + more) in
      let left = debt + added - last in
      if left >= debt && last_extra <= years then None else go left years (interest + added) last
  in
  go x.debt 0 0 0
