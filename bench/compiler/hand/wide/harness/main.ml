(* main <in.txt> <repeats> <untimed repeats>, writes rows.txt and ns.txt. Making the inputs is not timed. *)
open Prog

let whole = In_channel.with_open_bin Sys.argv.(1) In_channel.input_all
let at = ref 0
let out = Buffer.create 4096
let text () =
  let stop = String.index_from whole !at '\n' in
  let s = String.sub whole !at (stop - !at) in
  at := stop + 1;
  s
let num () = int_of_string (text ())
let array read = Array.init (num ()) (fun _ -> read ())
let dict read =
  let n = num () in
  List.init n (fun _ -> let k = text () in (k, read ()))
let opt read = if num () = 1 then Some (read ()) else None
let put_num n = Buffer.add_string out (string_of_int n); Buffer.add_char out '\n'
let put_text s = Buffer.add_string out s; Buffer.add_char out '\n'
let put_list put v = put_num (List.length v); List.iter put v
let put_opt put = function None -> put_num 0 | Some v -> put_num 1; put v
(*GLUE*)
let all () = at := 0; array read_in
let save path = Out_channel.with_open_bin path (fun f -> Buffer.output_buffer f out); Buffer.clear out

let () =
  let reps = int_of_string Sys.argv.(2) and warm = int_of_string Sys.argv.(3) in
  let raw = all () in
  put_num (Array.length raw);
  Array.iter (fun x -> write_out (solve x)) raw;
  save "rows.txt";
  let ns = ref 0. in
  for k = 0 to reps + warm - 1 do
    let xs = all () in
    Gc.minor (); (* what making the inputs left behind is not the program's to clean up *)
    let t = Unix.gettimeofday () in
    Array.iter (fun x -> ignore (Sys.opaque_identity (solve x))) xs;
    if k >= warm then ns := !ns +. (Unix.gettimeofday () -. t)
  done;
  put_num (int_of_float (!ns *. 1e9));
  save "ns.txt"
