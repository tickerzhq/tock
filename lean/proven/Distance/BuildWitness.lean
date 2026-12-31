-- SPDX-License-Identifier: Apache-2.0
import Proven.WitnessVerdict

/-! Writes the witness checker and its certificate: `lake build witness && .lake/build/bin/witness OUT CERT.lean`.
The bytes come from `witness.fastOk`, which is proved to give what `witness.compile` gives. Nothing here is
trusted: the certificate makes Lean's kernel compile the checker again and compare every byte. -/

open X86 X86.Count

def hex (b : List Byte) : String :=
  let digit (n : Nat) : Char := "0123456789abcdef".toList.getD n '0'
  String.ofList (b.flatMap fun x => [digit (x.toNat / 16), digit (x.toNat % 16)])

partial def hexRows (s : List Char) : List String :=
  if s.isEmpty then [] else s!"  0x{String.ofList (s.take 96)}" :: hexRows (s.drop 96)

def certificate (file : List Byte) : String :=
  "import Proven.WitnessVerdict\n\n" ++
  "/-! Written by `witness` (lean/proven/Distance/BuildWitness.lean): the witness checker and its theorem. -/\n\n" ++
  "open X86 X86.Count Proven.Distance\n\n" ++
  s!"/-- The witness checker, all {file.length} bytes of it. -/\n" ++
  s!"def program : List Byte := bytes {(file.length - 1) % 48 + 1} [\n{",\n".intercalate (hexRows (hex file).toList)}]\n\n" ++
  "set_option maxRecDepth 100000 in\n" ++
  "theorem made : witness.compile = some program := witness_compiled (by decide +kernel)\n\n" ++
  "/-- Every fair run of the program prints what the witness checker says, and a 1 means the rows commute and some
Pauli of weight at most `2 * halfOf input + 1` is a logical operator for them. -/\n" ++
  "theorem program_witnesses (input : List Byte) :\n" ++
  "    AnswersWhenRun program input s!\"{witness.run input}\\n\" ∧\n" ++
  "      (witness.run input = 1 → Valid (rowsOf input) ∧\n" ++
  "        ∃ p, Logical (rowsOf input) p ∧ p.weight ≤ 2 * halfOf input + 1) :=\n" ++
  "  witness_file_verdict program made input\n\n" ++
  "#print axioms program_witnesses\n"

def main (args : List String) : IO UInt32 := do
  match args with
  | [out, cert] =>
    let some file := witness.fastOk | IO.eprintln "the compiler refused the witness checker"; return 1
    IO.FS.writeBinFile out ⟨(file.map fun x => UInt8.ofNat x.toNat).toArray⟩
    IO.setAccessRights out ⟨⟨true, true, true⟩, ⟨true, false, true⟩, ⟨true, false, true⟩⟩
    IO.FS.writeFile cert (certificate file)
    IO.println s!"{file.length} bytes"
    return 0
  | _ => IO.eprintln "witness OUT CERT.lean"; return 2
