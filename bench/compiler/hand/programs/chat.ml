type message = { at : int; who : string; text : string }
type block = { who : string; first : int; last : int; text : string; reply : string option }

let split text =
  if not (String.starts_with ~prefix:"@" text) then (None, text)
  else
    match String.index_opt text ' ' with
    | Some space when space > 1 ->
        let rest = String.sub text (space + 1) (String.length text - space - 1) in
        (Some (String.sub text 1 (space - 1)), rest)
    | _ -> (None, text)

let solve (messages : message array) =
  let add blocks (m : message) =
    let reply, text = split m.text in
    match blocks with
    | last :: rest when reply = None && String.equal last.who m.who && m.at - last.last <= 5 ->
        { last with last = m.at; text = String.concat " / " [ last.text; text ] } :: rest
    | _ -> { who = m.who; first = m.at; last = m.at; text; reply } :: blocks
  in
  List.rev (Array.fold_left add [] messages)
