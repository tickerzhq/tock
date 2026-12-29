type link = { a : string; b : string; minutes : int }
type input = { links : link array; start : string; off : string array }
type reached = { name : string; at : int }
type out = { times : reached list; missed : string list }

let solve x =
  let times = Hashtbl.create 16 in
  Hashtbl.replace times x.start 0;
  let pass a b minutes =
    match Hashtbl.find_opt times a with
    | None -> false
    | Some _ when a <> x.start && Array.mem a x.off -> false
    | Some at -> (
        let at = at + minutes in
        match Hashtbl.find_opt times b with
        | Some known when known <= at -> false
        | _ ->
            Hashtbl.replace times b at;
            true)
  in
  let changed = ref true in
  while !changed do
    changed := false;
    Array.iter
      (fun l ->
        if pass l.a l.b l.minutes then changed := true;
        if pass l.b l.a l.minutes then changed := true)
      x.links
  done;
  let miss missed name = if Hashtbl.mem times name || List.mem name missed then missed else name :: missed in
  let missed = Array.fold_left (fun missed l -> miss (miss missed l.a) l.b) [] x.links in
  let reached = Hashtbl.fold (fun name at all -> { name; at } :: all) times [] in
  let order p q = if p.at <> q.at then Int.compare p.at q.at else String.compare p.name q.name in
  { times = List.sort order reached; missed = List.sort String.compare missed }
