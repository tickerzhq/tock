type input = { coins : (string * int) list; pay : int }
type used = { value : int; count : int }

let solve x =
  let coins = List.map (fun (value, have) -> (int_of_string value, have)) x.coins in
  let coins = Array.of_list (List.sort (fun (a, _) (b, _) -> Int.compare b a) coins) in
  let size = Array.length coins in
  let used = Array.make size 0 in
  let best = ref max_int and counts = ref [||] in
  let rec search i left n =
    if n < !best then
      if left = 0 then begin
        best := n;
        counts := Array.copy used
      end
      else if i < size then begin
        let value, have = coins.(i) in
        for k = min have (left / value) downto 0 do
          used.(i) <- k;
          search (i + 1) (left - (k * value)) (n + k)
        done
      end
  in
  search 0 x.pay 0;
  if !best = max_int then None
  else
    let paid = Array.map2 (fun (value, _) count -> { value; count }) coins !counts in
    Some (List.filter (fun u -> u.count > 0) (Array.to_list paid))
