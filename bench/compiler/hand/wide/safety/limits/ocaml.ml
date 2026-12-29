let () =
  let n = int_of_string Sys.argv.(1) and i = ref 0 in
  while n = 0 do incr i done;
  print_endline (string_of_int (n + 1))
