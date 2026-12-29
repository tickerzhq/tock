type cost = { by : string; amount : int; shared : string array option }
type input = { people : string array; costs : cost array }
type payment = { payer : string; payee : string; cents : int }

let solve x =
  let balance = Hashtbl.create 16 in
  Array.iter (fun name -> Hashtbl.replace balance name 0) x.people;
  let add name n = Hashtbl.replace balance name (Hashtbl.find balance name + n) in
  Array.iter
    (fun cost ->
      let shared = Option.value cost.shared ~default:x.people in
      let n = Array.length shared in
      let each = cost.amount / n and extra = cost.amount mod n in
      add cost.by cost.amount;
      Array.iteri (fun i name -> add name (if i < extra then -each - 1 else -each)) shared)
    x.costs;
  let names = Array.copy x.people in
  Array.sort String.compare names;
  let rec settle payments =
    let payer = ref "" and payee = ref "" and owes = ref 0 and owed = ref 0 in
    Array.iter
      (fun name ->
        let b = Hashtbl.find balance name in
        if b < !owes then begin
          payer := name;
          owes := b
        end;
        if b > !owed then begin
          payee := name;
          owed := b
        end)
      names;
    if !owes = 0 || !owed = 0 then List.rev payments
    else begin
      let cents = min (- !owes) !owed in
      Hashtbl.replace balance !payer (!owes + cents);
      Hashtbl.replace balance !payee (!owed - cents);
      settle ({ payer = !payer; payee = !payee; cents } :: payments)
    end
  in
  settle []
