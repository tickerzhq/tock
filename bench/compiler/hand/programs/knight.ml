type cell = { r : int; c : int }
type input = { rows : string array; start : cell; goal : cell }

let jumps = [| (1, 2); (2, 1); (-1, 2); (-2, 1); (1, -2); (2, -1); (-1, -2); (-2, -1) |]

exception Found of int

let solve { rows; start; goal } =
  if start = goal then 0
  else
    let h = Array.length rows and w = String.length rows.(0) in
    let seen = Array.make_matrix h w false in
    seen.(start.r).(start.c) <- true;
    let queue = Queue.create () in
    Queue.add (start.r, start.c, 0, false) queue;
    try
      while not (Queue.is_empty queue) do
        let r, c, moves, wait = Queue.take queue in
        if wait then Queue.add (r, c, moves + 1, false) queue
        else
          Array.iter
            (fun (dr, dc) ->
              let y = r + dr and z = c + dc in
              if y >= 0 && y < h && z >= 0 && z < w && not seen.(y).(z) then
                let cell = rows.(y).[z] in
                if cell <> '#' then begin
                  if y = goal.r && z = goal.c then raise_notrace (Found (moves + 1));
                  seen.(y).(z) <- true;
                  Queue.add (y, z, moves + 1, cell = '~') queue
                end)
            jumps
      done;
      -1
    with Found moves -> moves
