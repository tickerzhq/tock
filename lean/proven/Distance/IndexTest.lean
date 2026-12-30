-- SPDX-License-Identifier: Apache-2.0
import Proven.Fast

/-! A test of `xor`, `get` and `setAt`, the parts of the machine language that a distance checker needs.
The machine keeps the exclusive or of every byte, and a table of four values that it reads and writes at a
place the input picks. Run with `lake build indexed && .lake/build/bin/indexed`: it checks that the compiler
refuses a read and a write past the last variable, compiles the machine, runs
the file on Linux for each input below, and compares what it prints with `Machine.run`, which the
compiler is proved to agree with. -/

open X86 X86.Count Expr Stmt

/-- Variables: 0 the byte, 1 the exclusive or so far, 2 to 5 a table, 6 the place last read. -/
def indexed : Machine where
  vars := [(0, 255), (0, 255), (10, 255), (20, 255), (40, 255), (80, 255), (0, 255)]
  step := .seq (.set 1 (xor (var 1) (var 0)))
    (.seq (.set 6 (get 2 (cap (var 0) 3)))
      (.seq (.set 5 (xor (var 6) (const 1)))
        (.setAt 2 (cap (xor (var 0) (const 1)) 3) (cap (add (var 6) (var 1)) 255))))
  finish := .skip
  plus := add (mul (var 1) (const 1000)) (add (get 2 (cap (var 1) 3)) (var 6))
  minus := const 0

/-- Reads past the last variable when the byte is 2 or more, so the compiler must refuse it. -/
def outside : Machine := { indexed with plus := get 4 (cap (var 0) 3) }

/-- Writes past the last variable when the byte is 3, so the compiler must refuse it too. -/
def outsideWrite : Machine := { indexed with step := .setAt 4 (cap (var 0) 3) (const 1) }

def toBytes (s : String) : List Byte := s.toUTF8.toList.map fun x => BitVec.ofNat 8 x.toNat

def main : IO UInt32 := do
  if outside.fast.isSome then IO.eprintln "the compiler took a read past the last variable"; return 1
  if outsideWrite.fast.isSome then IO.eprintln "the compiler took a write past the last variable"; return 1
  -- `fast` is proved to give what `compile` gives (`Machine.fast_eq`), in less time.
  let some file := indexed.fast | IO.eprintln "the compiler refused the machine"; return 1
  let out := "Distance/out/indexed"
  IO.FS.createDirAll "Distance/out"
  IO.FS.writeBinFile out ⟨(file.map fun x => UInt8.ofNat x.toNat).toArray⟩
  IO.setAccessRights out ⟨⟨true, true, true⟩, ⟨true, false, true⟩, ⟨true, false, true⟩⟩
  -- Short inputs: `Machine.run`, run by Lean, takes time that grows fast with the length.
  let inputs := ["", "\x00", "\x01", "\x02", "\x03", "\x07", "ab", "abc", "\x03\x03\x01", "hi!", "\x00\x01\x02\x03"]
  let mut bad := 0
  for s in inputs do
    -- The input goes through a file, so the program sees its end at once.
    IO.FS.writeBinFile "Distance/out/indexed.in" s.toUTF8
    let done ← IO.Process.output { cmd := "sh", args := #["-c", s!"{out} < Distance/out/indexed.in"] }
    let printed := done.stdout
    let status := done.exitCode
    let want := s!"{indexed.run (toBytes s)}\n"
    if printed != want || status != 0 then
      IO.eprintln s!"input {repr s}: the file printed {repr printed} with status {status}, the meaning says {repr want}"
      bad := bad + 1
  IO.println s!"{inputs.length - bad} of {inputs.length} inputs agree"
  return if bad == 0 then 0 else 1
