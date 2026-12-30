-- SPDX-License-Identifier: Apache-2.0
import Proven.Verdict

/-! Writes the distance checker and its certificate: `lake build distance && .lake/build/bin/distance OUT CERT.lean`.
The bytes come from `checker.fastOk`, which is proved to give what `checker.compile` gives. Nothing here is
trusted: the certificate makes Lean's kernel compile the checker again and compare every byte. -/

open X86 X86.Count

def hex (b : List Byte) : String :=
  let digit (n : Nat) : Char := "0123456789abcdef".toList.getD n '0'
  String.ofList (b.flatMap fun x => [digit (x.toNat / 16), digit (x.toNat % 16)])

partial def hexRows (s : List Char) : List String :=
  if s.isEmpty then [] else s!"  0x{String.ofList (s.take 96)}" :: hexRows (s.drop 96)

def certificate (file : List Byte) : String :=
  "import Proven.Verdict\n\n" ++
  "/-! Written by `distance` (lean/proven/Distance/Build.lean): the distance checker and its theorem. -/\n\n" ++
  "open X86 X86.Count Proven.Distance\n\n" ++
  s!"/-- The checker, all {file.length} bytes of it. -/\n" ++
  s!"def program : List Byte := bytes {(file.length - 1) % 48 + 1} [\n{",\n".intercalate (hexRows (hex file).toList)}]\n\n" ++
  "set_option maxRecDepth 100000 in\n" ++
  "theorem made : checker.compile = some program := checker_compiled (by decide +kernel)\n\n" ++
  "/-- Every fair run of the program prints what the checker says, and a 1 means every Pauli of weight at
most `halfOf input` has its own syndrome, so the distance is at least `2 * halfOf input + 1`. -/\n" ++
  "theorem program_checks (input : List Byte) :\n" ++
  "    AnswersWhenRun program input s!\"{checker.run input}\\n\" ∧\n" ++
  "      (checker.run input = 1 → DistinctUpTo (rowsOf input) (halfOf input) ∧\n" ++
  "        NoQuietPauli (rowsOf input) (2 * halfOf input)) :=\n" ++
  "  file_verdict program made input\n\n" ++
  "#print axioms program_checks\n"

def main (args : List String) : IO UInt32 := do
  match args with
  | [out, cert] =>
    let some file := checker.fastOk | IO.eprintln "the compiler refused the checker"; return 1
    IO.FS.writeBinFile out ⟨(file.map fun x => UInt8.ofNat x.toNat).toArray⟩
    IO.setAccessRights out ⟨⟨true, true, true⟩, ⟨true, false, true⟩, ⟨true, false, true⟩⟩
    IO.FS.writeFile cert (certificate file)
    IO.println s!"{file.length} bytes"
    return 0
  | _ => IO.eprintln "distance OUT CERT.lean"; return 2
