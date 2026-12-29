type input = { cards : int array; steps : string array }

let solve x =
  let step cards text =
    let size = Array.length cards in
    match String.split_on_char ' ' text with
    | [ "cut"; n ] ->
        let n = int_of_string n in
        let at = if n < 0 then size + n else n in
        Array.append (Array.sub cards at (size - at)) (Array.sub cards 0 at)
    | [ "deal"; n ] ->
        let n = int_of_string n in
        let out = Array.make size 0 and k = ref 0 in
        for pile = 0 to min n size - 1 do
          let i = ref (pile + ((size - 1 - pile) / n * n)) in
          while !i >= 0 do
            out.(!k) <- cards.(!i);
            incr k;
            i := !i - n
          done
        done;
        out
    | [ "flip" ] -> Array.init size (fun i -> cards.(size - 1 - i))
    | [ "burn" ] -> if size > 0 then Array.sub cards 1 (size - 1) else cards
    | _ ->
        let half = (size + 1) / 2 in
        Array.init size (fun i -> if i land 1 = 0 then cards.(i / 2) else cards.(half + (i / 2)))
  in
  Array.to_list (Array.fold_left step x.cards x.steps)
