type guess = { letters : string; black : int; white : int }
type input = { colors : string; guesses : guess array }
type out = { left : int; first : string option }

let fits letters a b c { letters = guess; black; white } =
  let one x y = if Char.equal x y then 1 else 0 in
  let exact = one guess.[0] a + one guess.[1] b + one guess.[2] c in
  exact = black
  &&
  let shared = ref 0 in
  for i = 0 to Array.length letters - 1 do
    let l = letters.(i) in
    let g = one guess.[0] l + one guess.[1] l + one guess.[2] l in
    let s = one a l + one b l + one c l in
    shared := !shared + min g s
  done;
  !shared - exact = white

let solve x =
  let letters = Array.init (String.length x.colors) (String.get x.colors) in
  Array.sort Char.compare letters;
  let left = ref 0 and first = ref None in
  Array.iter
    (fun a ->
      Array.iter
        (fun b ->
          Array.iter
            (fun c ->
              if Array.for_all (fits letters a b c) x.guesses then begin
                incr left;
                if !first = None then first := Some (Printf.sprintf "%c%c%c" a b c)
              end)
            letters)
        letters)
    letters;
  { left = !left; first = !first }
