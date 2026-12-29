type event = { at : int; what : string; car : string }
type input = { places : int; events : event array }
type out = { earned : int; refused : int; inside : string list }

let solve x =
  let earned = ref 0 and refused = ref 0 in
  let inside = ref [] in
  Array.iter
    (fun e ->
      let parked = List.assoc_opt e.car !inside in
      match (e.what, parked) with
      | "in", None when List.length !inside < x.places -> inside := (e.car, e.at) :: !inside
      | "in", _ -> incr refused
      | _, None -> ()
      | _, Some since ->
          let stay = e.at - since in
          if stay > 15 then earned := !earned + min 12 (2 * ((stay + 59) / 60));
          inside := List.remove_assoc e.car !inside)
    x.events;
  { earned = !earned; refused = !refused; inside = List.rev_map fst !inside }
