-- Copyright 2026 Anthropic PBC
-- SPDX-License-Identifier: Apache-2.0
-- Changed from x86-demo/X86Demo/Proofs/Correct.lean of Rattle: the compiler here is
-- `Proven.Machine`, whose programs read their input and loop over it.
module

public import Proven.Machine
public import Proven.Logic
public import X86Demo.Proofs.Correct

/-! The compiler of `Proven.Machine` is correct: for every program that passes its checks and every
input, the file reads all of the input and prints what the program means. -/

@[expose] public section
namespace X86.Count
open User Linux WpEnv Demo
variable {X : Setting} {rest : Code} {g : Table Gpr U64} {stack temps : List U64}
  {out : Traces} {env most : Env} {n : Nat}

/-! ## Values -/

theorem Env.get_set {i j v} : (env.set i v) j = if j = i then v else env j := rfl

/-- The first `n` variables stay within their bounds. -/
def Within (n : Nat) (most env : Env) : Prop := ∀ i, i < n → env i ≤ most i

theorem mostFrom_le {base j k : Nat} (le : j ≤ k) : most (base + j) ≤ mostFrom most base k := by
  induction k with
  | zero => cases Nat.le_zero.mp le; exact Nat.le_refl _
  | succ k ih =>
    rw [mostFrom]
    by_cases h : j ≤ k
    · exact Nat.le_trans (ih h) (Nat.le_max_left _ _)
    · rw [show j = k + 1 by omega]; exact Nat.le_max_right _ _

theorem leastFrom_le {base j k : Nat} (le : j ≤ k) : leastFrom most base k ≤ most (base + j) := by
  induction k with
  | zero => cases Nat.le_zero.mp le; exact Nat.le_refl _
  | succ k ih =>
    rw [leastFrom]
    by_cases h : j ≤ k
    · exact Nat.le_trans (Nat.min_le_left _ _) (ih h)
    · rw [show j = k + 1 by omega]; exact Nat.min_le_right _ _

theorem Expr.within {e : Expr} (ok : e.ok n most) (w : Within n most env) :
    e.eval env ≤ e.bound most ∧ e.bound most < limit := by
  induction e with
  | const c => simpa [Expr.ok, eval, bound] using ok
  | var i =>
    simp only [Expr.ok, Bool.and_eq_true, ltb_iff] at ok
    exact ⟨w i ok.1, ok.2⟩
  | add a b iha ihb =>
    simp only [Expr.ok, Bool.and_eq_true, ltb_iff] at ok
    have := iha ok.1.1
    have := ihb ok.1.2
    simp only [eval, bound]
    omega
  | sub a b iha ihb =>
    simp only [Expr.ok, Bool.and_eq_true] at ok
    have := iha ok.1
    simp only [eval, bound]
    omega
  | mul a b iha ihb =>
    simp only [Expr.ok, Bool.and_eq_true, ltb_iff] at ok
    exact ⟨Nat.mul_le_mul (iha ok.1.1).1 (ihb ok.1.2).1, ok.2⟩
  | isZero a =>
    simp only [eval, bound, limit]
    split <;> omega
  | cap a c iha =>
    simp only [Expr.ok, Bool.and_eq_true, ltb_iff] at ok
    have := iha ok.1
    simp only [eval, bound]
    omega
  | xor a b iha ihb =>
    simp only [Expr.ok, Bool.and_eq_true, ltb_iff] at ok
    have ha := (iha ok.1.1).1
    have hb := (ihb ok.1.2).1
    refine ⟨?_, ok.2⟩
    simp only [eval, bound, wide]
    have top := Nat.lt_log2_self (n := max (a.bound most) (b.bound most))
    have := Nat.xor_lt_two_pow (Nat.lt_of_le_of_lt (Nat.le_trans ha (Nat.le_max_left _ _)) top)
      (Nat.lt_of_le_of_lt (Nat.le_trans hb (Nat.le_max_right _ _)) top)
    omega
  | get base i ih =>
    simp only [Expr.ok, Bool.and_eq_true, ltb_iff] at ok
    have hi := (ih ok.1.1).1
    refine ⟨?_, ok.2⟩
    simp only [eval, bound]
    exact Nat.le_trans (w _ (by omega)) (mostFrom_le hi)

theorem Expr.small {e : Expr} (ok : e.ok n most) (w : Within n most env) :
    e.eval env < limit := Nat.lt_of_le_of_lt (e.within ok w).1 (e.within ok w).2

theorem Within.set {i v} (w : Within n most env) (small : v ≤ most i) :
    Within n most (env.set i v) := by
  intro j inside
  rw [Env.get_set]
  split
  · simp_all
  · exact w j inside

theorem Stmt.within {s : Stmt} (ok : s.ok n most) (w : Within n most env) :
    Within n most (s.run env) := by
  induction s generalizing env with
  | skip => exact w
  | set i e =>
    simp only [Stmt.ok, Bool.and_eq_true, leb_iff] at ok
    exact w.set (Nat.le_trans (e.within ok.1.2 w).1 ok.2)
  | seq a b iha ihb =>
    simp only [Stmt.ok, Bool.and_eq_true] at ok
    exact ihb ok.2 (iha ok.1 w)
  | ite e a b iha ihb =>
    simp only [Stmt.ok, Bool.and_eq_true] at ok
    rw [run]
    split
    · exact ihb ok.2 w
    · exact iha ok.1.2 w
  | setAt base i e =>
    simp only [Stmt.ok, Bool.and_eq_true, leb_iff] at ok
    exact w.set (Nat.le_trans (e.within ok.1.1.2 w).1
      (Nat.le_trans ok.2 (leastFrom_le (i.within ok.1.1.1 w).1)))

/-! ## Variables in memory -/

abbrev num (v : Nat) : U64 := .ofNat 64 v

/-- The slots of the first `n` variables, the last one on top. -/
def frame (env : Env) : Nat → List U64
  | 0 => []
  | n + 1 => num (env n) :: frame env n

theorem length_frame : (frame env n).length = n := by
  induction n with
  | zero => rfl
  | succ n ih => rw [frame, List.length_cons, ih]

theorem frame_above {i v} (over : n ≤ i) : frame (env.set i v) n = frame env n := by
  induction n with
  | zero => rfl
  | succ n ih =>
    rw [frame, frame, ih (by omega), Env.get_set, if_neg (by omega)]

theorem frame_split {i} (inside : i < n) : ∃ front, frame env n = front ++ num (env i) :: frame env i ∧
    ∀ v, frame (env.set i v) n = front ++ num v :: frame env i := by
  induction n with
  | zero => cases inside
  | succ n ih =>
    by_cases last : i = n
    · subst last
      refine ⟨[], rfl, fun v => ?_⟩
      rw [frame, frame_above (Nat.le_refl _), Env.get_set, if_pos rfl]
      rfl
    · have ⟨front, here, after⟩ := ih (by omega)
      refine ⟨num (env n) :: front, by rw [frame, here]; rfl, fun v => ?_⟩
      rw [frame, after, Env.get_set, if_neg (by omega)]
      rfl

theorem above_eq {i w} : above (i + 1) = pointer (w :: frame env i) ∧
    above i = pointer (frame env i) := by
  simp [above, pointer, length_frame]

/-! ## Rules -/

namespace Ends

theorem ifNonzero {r body} (yes : g.get r ≠ 0#64 → Ends X (body ++ rest) g stack out)
    (no : g.get r = 0#64 → Ends X rest g stack out) :
    Ends X (Count.ifNonzero r body ++ rest) g stack out :=
  fun here => branch (taken := g.get r == 0#64) (fun _ zf _ => zf)
    here.tail.tail.after (address_add (body := body) here.tail.tail) (by simpa using no) (by simpa using yes) here

theorem skipOver {body} (k : ∀ g', g'.get .rsp = g.get .rsp → Ends X rest g' stack out) :
    Ends X (Count.skipOver body ++ (body ++ rest)) g stack out := by
  exact .movImm fun here => branch (target := rest) (taken := true) (fun _ zf _ => zf)
    (Setting.EndsWith.after (body := body) here.tail.tail)
    (address_add (body := body) here.tail.tail) (fun _ => k _ rfl) nofun here

theorem forget (k : Ends X rest g [] out) : Ends X rest g stack out := by
  induction stack with
  | nil => exact k
  | cons w stack ih => exact fun here _ v m => ih here _ v m.pop

theorem load {dst i} (inside : i < n) (rsp : g.get .rsp = pointer (temps ++ frame env n))
    (other : dst ≠ .rsp ∧ dst ≠ .rdx)
    (k : ∀ g', g'.get .rsp = pointer (temps ++ frame env n) → g'.get dst = num (env i) →
      Ends X rest g' (temps ++ frame env n) out) :
    Ends X (Count.load dst i ++ rest) g (temps ++ frame env n) out := by
  have ⟨front, here, _⟩ := frame_split (env := env) inside
  refine .mov (.movImm ?_)
  rw [here, ← List.append_assoc] at rsp k ⊢
  refine .popAt (front := temps ++ front) above_eq.1 (.mov (k _ ?_ ?_))
  · rw [Table.get_set', if_pos rfl]
    simpa [Table.get_set', other.2.symm] using rsp
  · simp [Table.get_set', other.1, other.1.symm]

/-- As `load`, from the slot whose address is in `rcx`. -/
theorem loadFrom {i} (inside : i < n) (rsp : g.get .rsp = pointer (temps ++ frame env n))
    (rcx : g.get .rcx = above (i + 1))
    (k : ∀ g', g'.get .rsp = pointer (temps ++ frame env n) → g'.get .rax = num (env i) →
      Ends X rest g' (temps ++ frame env n) out) :
    Ends X ([Demo.mov .rdx .rsp, Demo.mov .rsp .rcx, Demo.pop .rax, Demo.mov .rsp .rdx] ++ rest) g (temps ++ frame env n) out := by
  have ⟨front, here, _⟩ := frame_split (env := env) inside
  refine .mov (.mov ?_)
  rw [here, ← List.append_assoc] at rsp k ⊢
  refine .popAt (front := temps ++ front) ?_ (.mov (k _ ?_ ?_))
  · simpa [Table.get_set', rcx] using (above_eq (env := env) (i := i) (w := num (env i))).1
  · rw [Table.get_set', if_pos rfl]
    simpa [Table.get_set'] using rsp
  · simp [Table.get_set']

theorem store {src i w} (inside : i < n) (rsp : g.get .rsp = pointer (temps ++ frame env n))
    (value : g.get src = num w) (other : src ≠ .rsp ∧ src ≠ .rdx)
    (k : ∀ g', g'.get .rsp = pointer (temps ++ frame (env.set i w) n) →
      Ends X rest g' (temps ++ frame (env.set i w) n) out) :
    Ends X (Count.store src i ++ rest) g (temps ++ frame env n) out := by
  have ⟨front, here, after⟩ := frame_split (env := env) inside
  have same : pointer (temps ++ frame (env.set i w) n) = pointer (temps ++ frame env n) := by
    simp [pointer, length_frame]
  rw [same, after] at k
  refine .mov (.movImm ?_)
  rw [here] at rsp k ⊢
  simp only [← List.append_assoc] at rsp k ⊢
  refine .pushAt (front := temps ++ front) (w' := num w) ?_ (above_eq (w := 0#64)).2 (.mov (k _ ?_))
  · simp_all [Table.get_set']
  · simp_all [Table.get_set']

/-- As `store`, of `rax`, to the slot whose address is in `rcx`. -/
theorem storeFrom {i w} (inside : i < n) (rsp : g.get .rsp = pointer (temps ++ frame env n))
    (rcx : g.get .rcx = above i) (value : g.get .rax = num w)
    (k : ∀ g', g'.get .rsp = pointer (temps ++ frame (env.set i w) n) →
      Ends X rest g' (temps ++ frame (env.set i w) n) out) :
    Ends X ([Demo.mov .rdx .rsp, Demo.mov .rsp .rcx, Demo.push .rax, Demo.mov .rsp .rdx] ++ rest) g
      (temps ++ frame env n) out := by
  have ⟨front, here, after⟩ := frame_split (env := env) inside
  have same : pointer (temps ++ frame (env.set i w) n) = pointer (temps ++ frame env n) := by
    simp [pointer, length_frame]
  rw [same, after] at k
  refine .mov (.mov ?_)
  rw [here] at rsp k ⊢
  simp only [← List.append_assoc] at rsp k ⊢
  refine .pushAt (front := temps ++ front) (w' := num w) ?_ ?_ (.mov (k _ ?_))
  · simp_all [Table.get_set']
  · simpa [Table.get_set', rcx] using (above_eq (env := env) (i := i) (w := 0#64)).2
  · simp_all [Table.get_set']

end Ends

/-! ## Arithmetic -/

theorem toNat_num {a : Nat} (ha : a < limit) : BitVec.toNat (num a) = a :=
  Nat.mod_eq_of_lt (Nat.lt_trans ha (by decide))

theorem msb_sub {a b : Nat} (ha : a < limit) (hb : b < limit) :
    (num a - num b).msb = decide (a < b) := by
  show BitVec.msb (num a - num b) = _
  rw [BitVec.msb_eq_decide, decide_eq_decide, BitVec.toNat_sub, toNat_num ha, toNat_num hb]
  unfold limit at ha hb
  omega

theorem sub_num {a b : Nat} (le : b ≤ a) (ha : a < limit) : num a - num b = num (a - b) := by
  rw [← BitVec.toNat_inj, BitVec.toNat_sub, toNat_num ha, toNat_num (Nat.lt_of_le_of_lt le ha),
    toNat_num (Nat.lt_of_le_of_lt (Nat.sub_le ..) ha)]
  unfold limit at ha
  omega

theorem mul_num {a b : Nat} : num a * num b = num (a * b) := (BitVec.ofNat_mul ..).symm

theorem above_sub {base v : Nat} (room : 8 * (base + v + 1) ≤ stackTop) :
    above (base + 1) - num v * num 8 = above (base + v + 1) := by
  rw [mul_num, ← BitVec.toNat_inj]
  simp only [above, BitVec.toNat_sub, BitVec.toNat_ofNat, stackTop, ELF_ET_DYN_BASE] at room ⊢
  omega

theorem above_sub' {base v : Nat} (room : 8 * (base + v) ≤ stackTop) :
    above base - num v * num 8 = above (base + v) := by
  rw [mul_num, ← BitVec.toNat_inj]
  simp only [above, BitVec.toNat_sub, BitVec.toNat_ofNat, stackTop, ELF_ET_DYN_BASE] at room ⊢
  omega

theorem num_zero {a : Nat} (ha : a < limit) : num a = 0#64 ↔ a = 0 := by
  rw [← BitVec.toNat_inj, toNat_num ha]
  rfl

/-! ## Expressions and statements -/

theorem Ends.expr {e : Expr} (ok : e.ok n most) (w : Within n most env)
    (rsp : g.get .rsp = pointer (temps ++ frame env n))
    (room : (temps ++ frame env n).length + (assemble e.code).length ≤ X.file.length)
    (k : ∀ g', g'.get .rsp = pointer (temps ++ frame env n) → g'.get .rax = num (e.eval env) →
      Ends X rest g' (temps ++ frame env n) out) :
    Ends X (e.code ++ rest) g (temps ++ frame env n) out := by
  have pushes : (assemble [Demo.push .rax]).length = 1 := by decide +kernel
  induction e generalizing rest g temps with
  | const c => exact .movImm (k _ rsp rfl)
  | var i =>
    simp only [Expr.ok, Bool.and_eq_true, ltb_iff] at ok
    exact .load ok.1 rsp (by decide) k
  | add a b iha ihb =>
    simp only [Expr.ok, Bool.and_eq_true, ltb_iff] at ok
    simp only [Expr.code, List.append_assoc, assemble_append, List.length_append] at room ⊢
    refine ihb ok.1.2 rsp (by simp; omega) fun g rsp second => .push second rsp (by simp; omega) ?_
    refine iha (temps := _ :: temps) ok.1.1 rfl (by simp; omega) fun g rsp first => .pop rsp ?_
    refine .alu <| k _ rfl ?_
    erw [first]
    exact (BitVec.ofNat_add ..).symm
  | sub a b iha ihb =>
    simp only [Expr.ok, Bool.and_eq_true] at ok
    have sa := a.small ok.1 w
    have sb := b.small ok.2 w
    simp only [Expr.code, List.append_assoc, assemble_append, List.length_append] at room ⊢
    refine ihb ok.2 rsp (by simp; omega) fun g rsp second => .push second rsp (by simp; omega) ?_
    refine iha (temps := _ :: temps) ok.1 rfl (by simp; omega) fun g rsp first => .pop rsp ?_
    refine .alu ?_
    refine .ifNegative (fun yes => .movImm (k _ rfl ?_)) fun no => k _ rfl ?_
    · replace yes : (g.get .rax - num (b.eval env)).msb = true := yes
      rw [first, msb_sub sa sb, decide_eq_true_iff] at yes
      rw [Expr.eval, Nat.sub_eq_zero_of_le (Nat.le_of_lt yes)]
      rfl
    · replace no : (g.get .rax - num (b.eval env)).msb = false := no
      rw [first, msb_sub sa sb, decide_eq_false_iff_not, Nat.not_lt] at no
      show g.get .rax - num (b.eval env) = _
      rw [first]
      exact sub_num no sa
  | mul a b iha ihb =>
    simp only [Expr.ok, Bool.and_eq_true, ltb_iff] at ok
    simp only [Expr.code, List.append_assoc, assemble_append, List.length_append] at room ⊢
    refine ihb ok.1.2 rsp (by simp; omega) fun g rsp second => .push second rsp (by simp; omega) ?_
    refine iha (temps := _ :: temps) ok.1.1 rfl (by simp; omega) fun g rsp first => .pop rsp ?_
    refine .binary <| k _ rfl ?_
    erw [first]
    exact mul_num
  | isZero a iha =>
    have sa := a.small ok w
    simp only [Expr.code, List.append_assoc, assemble_append, List.length_append] at room ⊢
    refine iha ok rsp (by simp; omega) fun g rsp value => .mov <| .movImm ?_
    refine .ifNonzero (fun yes => .movImm (k _ rsp ?_)) fun no => k _ rsp ?_
    · replace yes : g.get .rax ≠ 0#64 := yes
      rw [value, ne_eq, num_zero sa] at yes
      rw [Expr.eval, if_neg yes]
      rfl
    · replace no : g.get .rax = 0#64 := no
      rw [value, num_zero sa] at no
      rw [Expr.eval, if_pos no]
      rfl
  | cap a c iha =>
    simp only [Expr.ok, Bool.and_eq_true, ltb_iff] at ok
    have sa := a.small ok.1 w
    simp only [Expr.code, List.append_assoc, assemble_append, List.length_append] at room ⊢
    refine iha ok.1 rsp (by simp; omega) fun g rsp value => .movImm <| .alu ?_
    refine .ifNegative (fun yes => .movImm (k _ rsp ?_)) fun no => k _ rsp ?_
    · replace yes : (num c - g.get .rax).msb = true := yes
      rw [value, msb_sub ok.2 sa, decide_eq_true_iff] at yes
      rw [Expr.eval, Nat.min_eq_right (Nat.le_of_lt yes)]
      rfl
    · replace no : (num c - g.get .rax).msb = false := no
      rw [value, msb_sub ok.2 sa, decide_eq_false_iff_not, Nat.not_lt] at no
      rw [Expr.eval, Nat.min_eq_left no]
      exact value
  | xor a b iha ihb =>
    simp only [Expr.ok, Bool.and_eq_true, ltb_iff] at ok
    simp only [Expr.code, List.append_assoc, assemble_append, List.length_append] at room ⊢
    refine ihb ok.1.2 rsp (by simp; omega) fun g rsp second => .push second rsp (by simp; omega) ?_
    refine iha (temps := _ :: temps) ok.1.1 rfl (by simp; omega) fun g rsp first => .pop rsp ?_
    refine .alu <| k _ rfl ?_
    erw [first]
    exact BitVec.ofNat_xor.symm
  | get base i ih =>
    simp only [Expr.ok, Bool.and_eq_true, ltb_iff] at ok
    have hi := (i.within ok.1.1 w).1
    have fits : 8 * (base + i.eval env + 1) ≤ stackTop := by
      have := X.small
      have : (temps ++ frame env n).length = temps.length + n := by simp [length_frame]
      show 8 * (base + i.eval env + 1) ≤ 0x555555554000
      omega
    simp only [Expr.code, List.append_assoc, assemble_append, List.length_append] at room ⊢
    refine ih ok.1.1 rsp (by simp; omega) fun g rsp value => ?_
    refine .movImm <| .binary <| .movImm <| .alu ?_
    refine .loadFrom (i := base + i.eval env) (by omega) ?_ ?_ k
    · simpa [Table.get_set'] using rsp
    · simp only [Table.get_set']
      erw [value]
      exact above_sub fits

theorem Ends.stmt {s : Stmt} (ok : s.ok n most) (w : Within n most env)
    (rsp : g.get .rsp = pointer (temps ++ frame env n))
    (room : temps.length + n + (assemble s.code).length ≤ X.file.length)
    (k : ∀ g', g'.get .rsp = pointer (temps ++ frame (s.run env) n) →
      Ends X rest g' (temps ++ frame (s.run env) n) out) :
    Ends X (s.code ++ rest) g (temps ++ frame env n) out := by
  induction s generalizing rest g env with
  | skip => exact k _ rsp
  | set i e =>
    simp only [Stmt.ok, Bool.and_eq_true, ltb_iff] at ok
    simp only [Stmt.code, List.append_assoc, assemble_append, List.length_append] at room ⊢
    exact .expr ok.1.2 w rsp (by simp [length_frame]; omega) fun g rsp value =>
      .store ok.1.1 rsp value (by decide) k
  | seq a b iha ihb =>
    simp only [Stmt.ok, Bool.and_eq_true] at ok
    simp only [Stmt.code, List.append_assoc, assemble_append, List.length_append] at room ⊢
    exact iha ok.1 w rsp (by omega) fun g rsp => ihb ok.2 (a.within ok.1 w) rsp (by omega) k
  | ite e a b iha ihb =>
    simp only [Stmt.ok, Bool.and_eq_true] at ok
    have se := e.small ok.1.1 w
    simp only [Stmt.run] at k
    have sizes : (assemble (Count.ifNonzero .rax (a.code ++ Count.skipOver b.code))).length ≥
        (assemble a.code).length := by
      simp only [Count.ifNonzero, assemble_append, List.length_append]
      omega
    simp only [Stmt.code, List.append_assoc, assemble_append, List.length_append] at room ⊢
    refine .expr ok.1.1 w rsp (by simp [length_frame]; omega) fun g rsp value => ?_
    refine .ifNonzero (fun yes => ?_) fun no => ?_
    · have : e.eval env ≠ 0 := fun z => yes (by rw [value, z])
      rw [if_neg this] at k
      rw [List.append_assoc]
      exact iha ok.1.2 w rsp (by omega) fun g rsp => .skipOver fun g' same => k g' (same.trans rsp)
    · have : e.eval env = 0 := (num_zero se).1 (value.symm.trans no)
      rw [if_pos this] at k
      exact ihb ok.2 w rsp (by omega) k
  | setAt base i e =>
    simp only [Stmt.ok, Bool.and_eq_true, ltb_iff, leb_iff] at ok
    have hi := (i.within ok.1.1.1 w).1
    have fits : 8 * (base + i.eval env) ≤ stackTop := by
      have := X.small
      show 8 * (base + i.eval env) ≤ 0x555555554000
      omega
    simp only [Stmt.run] at k
    simp only [Stmt.code, storeAt, List.append_assoc, assemble_append, List.length_append] at room ⊢
    have pushes : (assemble [Demo.push .rax]).length = 1 := by decide +kernel
    refine .expr ok.1.1.2 w rsp (by simp [length_frame]; omega) fun g rsp value => ?_
    refine .push value rsp (by simp [length_frame]; have := X.small; omega) ?_
    refine .expr (temps := num (e.eval env) :: temps) ok.1.1.1 w (by simp [Table.get_set'])
      (by simp [length_frame]; omega) fun g rsp index => ?_
    refine .movImm <| .binary <| .movImm <| .alu ?_
    refine .pop (by simpa [Table.get_set'] using rsp) ?_
    refine .storeFrom (i := base + i.eval env) (by omega) (by simp [Table.get_set']) ?_
      (by simp [Table.get_set']) k
    simp only [Table.get_set']
    erw [index]
    exact above_sub' fits

/-! ## Printing

These four rules are Rattle's, restated for a program that has also read its input. -/

theorem Ends.pushChar {c} (rsp : g.get .rsp = pointer stack) (room : stack.length < X.file.length)
    (k : Ends X rest ((g.set .rdx (word c)).set .rsp (pointer (word c :: stack))) (word c :: stack)
      out) : Ends X (Demo.pushChar c ++ rest) g stack out :=
  .movImm (.push rfl rsp room k)

theorem Ends.digits {n sign} (small : n < 2 ^ 64) (rax : g.get .rax = .ofNat 64 n)
    (rbx : g.get .rbx = sign) (rsp : g.get .rsp = pointer stack)
    (room : stack.length + (Nat.toDigits 10 n).length ≤ X.file.length)
    (k : ∀ g, g.get .rbx = sign → g.get .rsp = pointer ((Nat.toDigits 10 n).map word ++ stack) →
      Ends X rest g ((Nat.toDigits 10 n).map word ++ stack) out) :
    Ends X (Demo.repeatUntilZero .rax pushDigit ++ rest) g stack out := by
  induction n using Nat.strongRecOn generalizing g stack with | ind n ih => ?_
  rw [Nat.toDigits_eq_if (by omega)] at room k
  refine .repeatUntilZero (by decide +kernel) fun tail again => ?_
  refine .movImm <| .movImm <| .divTen small rax rfl rfl <| .movImm <| .alu <|
    .push (word_digit (d := n % 10) (by omega)) rsp ?_ ?_
  · split at room <;> simp at room <;> omega
  have zero : Bits.ofNat 64 (n / 10) = 0#64 ↔ n < 10 := by simp [← BitVec.toNat_inj]; omega
  refine again _ _ _ (fun more => ?_) fun done => ?_
  · rw [if_neg (mt zero.2 more)] at room k
    have := mt zero.2 more
    exact ih (n / 10) (by omega) (by omega) rfl rbx rfl
      (by simp at room ⊢; omega) (by simpa using k)
  · rw [if_pos (zero.1 done)] at k
    rw [Nat.mod_eq_of_lt (zero.1 done)]
    exact k _ rbx rfl

theorem Ends.pushNumber {n : Int64} (rax : g.get .rax = n.toBitVec)
    (rsp : g.get .rsp = pointer stack) (room : stack.length + 20 < X.file.length)
    (k : ∀ g, g.get .rsp = pointer ((toString n).toList.map word ++ stack) →
      Ends X rest g ((toString n).toList.map word ++ stack) out) :
    Ends X (Demo.pushNumber ++ rest) g stack out := by
  have range := And.intro n.le_toInt n.toInt_lt
  have short := (Nat.length_toDigits_le_iff (b := 10) (n := n.toInt.natAbs) (k := 20) (by omega)
    (by omega)).2 (by omega)
  simp only [Demo.pushNumber, List.append_assoc]
  suffices positive : ∀ g : Table Gpr U64, g.get .rax = n.toBitVec.abs → g.get .rbx = n.toBitVec →
      g.get .rsp = pointer stack → Ends X _ g stack out from
    .mov <| .ifNegative
      (fun yes => .unary (positive _ (rax ▸ (if_pos yes).symm) rax rsp))
      fun no => positive _ (rax ▸ (if_neg (ne_true_of_eq_false no)).symm) rax rsp
  refine fun g rax rbx rsp => .digits (n := n.toInt.natAbs) (by omega)
    (rax.trans abs_eq) rbx rsp (by omega) fun g rbx rsp =>
      .ifNegative (fun yes => .pushChar rsp (by simp; omega) ?_) fun no => ?_
  · erw [toList_toString, if_pos (rbx ▸ yes :)] at k
    exact k _ rfl
  · erw [toList_toString, if_neg (ne_true_of_eq_false (rbx ▸ no :))] at k
    exact k _ rsp

theorem Ends.printStack {text : List Char} {bytes} (some : text ≠ [])
    (rsp : g.get .rsp = pointer (text.map word))
    (due : (bytes ++ text.map fun c => (word c).zext 8) = X.text)
    (k : ∀ g, Ends X rest g [] (Did X.input X.text)) :
    Ends X (Demo.printStack ++ rest) g (text.map word) (Did X.input bytes) := by
  induction text generalizing g bytes with | nil => contradiction | cons c text ih => ?_
  refine fun here _ _ m => repeatUntilZero (by decide +kernel) (fun tail again => ?_) here _ _ m
  have room := And.intro m.room X.small
  have empty : pointer [] - pointer (text.map word) = 0#64 ↔ text = [] := by
    rw [BitVec.sub_eq_iff_eq_add, BitVec.zero_add, ← BitVec.toNat_inj, ← List.length_eq_zero_iff]
    simp only [toNat_pointer, stackTop, ELF_ET_DYN_BASE,
      List.length_map, List.length_nil] at room ⊢
    omega
  simp only [List.append_assoc]
  refine .movImm <| .movImm <| .mov <| .movImm <| .write rfl rfl rsp rfl
    fun g kept fine => .alu <| .ifNegative (fun failed => nomatch fine.symm.trans failed) fun _ =>
      .pop (kept.trans rsp) <| .movImm <| .alu <| again _ _ _ (fun more => ?_) fun done => ?_
  · exact ih (mt empty.2 more) rfl ((List.append_assoc ..).trans due)
  · cases empty.1 done
    exact (due ▸ k _ :)

/-! ## The program -/

namespace Machine
variable {p : Machine}

structure Checked (p : Machine) : Prop where
  some : 0 < p.vars.length
  byte : 255 ≤ p.most 0
  start : Within p.vars.length p.most p.start
  step : p.step.ok p.vars.length p.most
  finish : p.finish.ok p.vars.length p.most
  plus : p.plus.ok p.vars.length p.most
  minus : p.minus.ok p.vars.length p.most

theorem checked (ok : p.ok = true) : p.Checked := by
  simp only [Machine.ok, Bool.and_eq_true, ltb_iff, leb_iff, List.all_eq_true] at ok
  obtain ⟨⟨⟨⟨⟨⟨some, byte⟩, vars⟩, step⟩, finish⟩, plus⟩, minus⟩ := ok
  refine ⟨some, byte, fun i inside => ?_, step, finish, plus, minus⟩
  have := vars _ (List.getElem_mem inside)
  simpa [Machine.start, Machine.most, List.getD_eq_getElem?_getD, inside] using this

theorem Checked.withByte (c : p.Checked) (w : Within p.vars.length p.most env) (b : Byte) :
    Within p.vars.length p.most (env.set 0 b.toNat) :=
  w.set (Nat.le_trans (Nat.le_of_lt_succ b.isLt) c.byte)

theorem Checked.fold (c : p.Checked) (w : Within p.vars.length p.most env) (bytes : List Byte) :
    Within p.vars.length p.most (bytes.foldl p.onByte env) := by
  induction bytes generalizing env with
  | nil => exact w
  | cons b bytes ih => exact ih (Stmt.within c.step (c.withByte w b))

end Machine

theorem frame_congr {env env' : Env} (same : ∀ i, i < n → env i = env' i) :
    frame env n = frame env' n := by
  induction n with
  | zero => rfl
  | succ n ih => rw [frame, frame, same n (by omega), ih fun i h => same i (by omega)]

theorem Ends.pushStart {done more : List (Nat × Nat)}
    (rsp : g.get .rsp = pointer (frame (fun i => ((done ++ more).getD i (0, 0)).1) done.length))
    (room : done.length + more.length ≤ X.file.length)
    (k : ∀ g', g'.get .rsp =
        pointer (frame (fun i => ((done ++ more).getD i (0, 0)).1) (done ++ more).length) →
      Ends X rest g' (frame (fun i => ((done ++ more).getD i (0, 0)).1) (done ++ more).length)
        out) :
    Ends X (Machine.pushStart more ++ rest) g
      (frame (fun i => ((done ++ more).getD i (0, 0)).1) done.length) out := by
  induction more generalizing done g with
  | nil =>
    simp only [List.append_nil] at k rsp ⊢
    exact k _ rsp
  | cons v more ih =>
    rw [List.length_cons] at room
    refine .movImm <| .push rfl rsp (by rw [length_frame]; omega) ?_
    have next := ih (done := done ++ [v]) (g := (g.set .rdx (num v.1)).set .rsp
      (pointer (num v.1 :: frame (fun i => ((done ++ v :: more).getD i (0, 0)).1) done.length)))
    simp only [List.append_assoc, List.singleton_append, List.length_append, List.length_singleton,
      frame] at next
    have here : ((done ++ v :: more).getD done.length (0, 0)).1 = v.1 := by simp
    rw [here] at next
    refine next rfl (by omega) ?_
    simpa only [List.length_append, List.length_cons] using k

theorem num_byte (b : Byte) : b.zext 64 = num b.toNat := by
  revert b
  decide +kernel

theorem Ends.readWord {past left bytes : List Byte} (split : X.input = past ++ left)
    (rsp : g.get .rsp = pointer stack) (room : stack.length < X.file.length)
    (done : left = [] → ∀ g', g'.get .rsp = pointer (0#64 :: stack) → g'.get .rax = 0#64 →
      Ends X rest g' (0#64 :: stack) (Did past bytes))
    (more : ∀ got tail, got ≠ [] → got.length ≤ 8 → left = got ++ tail → ∀ g',
      g'.get .rsp = pointer (num (lowFirst got) :: stack) → g'.get .rax = num got.length →
      Ends X rest g' (num (lowFirst got) :: stack) (Did (past ++ got) bytes))
    (failed : ∀ w g', (g'.get .rax).msb = true → Ends X rest g' (w :: stack) (Failed bytes)) :
    Ends X (Count.readWord ++ rest) g stack (Did past bytes) :=
  .movImm <| .push (w := 0#64) rfl rsp room <| .movImm <| .movImm <| .mov <| .movImm <|
    .read split rfl rfl rfl rfl (fun ended g' same rax => done ended g' same rax)
      (fun got tail some short parts g' same rax => more got tail some short parts g' same rax)
      fun w g' _ rax => failed w g' rax

/-- After a read that failed: exit with one, having written nothing. -/
theorem Ends.refuse {tail : Code} (rax : (g.get .rax).msb = true) :
    Ends X (Demo.ifNegative .rax (Demo.exit 1) ++ tail) g stack (Failed []) := by
  refine .ifNegative (fun _ => .exit fun trace failed => ?_) fun no => nomatch rax.symm.trans no
  show AnswersOrRefuses _ _ _ _
  rw [AnswersOrRefuses, if_pos failed.2.2]
  exact ⟨failed.1, failed.2.1, rfl⟩

theorem lowFirst_small {got : List Byte} (short : got.length ≤ 8) : lowFirst got < limit * 2 := by
  have := lowFirst_lt got
  have : 256 ^ got.length ≤ 256 ^ 8 := Nat.pow_le_pow_right (by decide) short
  unfold limit
  omega

/-- The bytes of one read, one at a time. -/
theorem Ends.bytes {p : Machine} (c : p.Checked) {got : List Byte}
    (w : Within p.vars.length p.most env)
    (size : codeSize (Count.repeatLong .rax p.byte) = codeSize (p.byte ++ [test .rax]) + 6)
    (some : got ≠ []) (short : got.length ≤ 8)
    (rsp : g.get .rsp = pointer (num got.length :: num (lowFirst got) :: frame env p.vars.length))
    (room : p.vars.length + 2 + (assemble p.step.code).length < X.file.length)
    (k : ∀ g', g'.get .rsp = pointer (num 0 :: num 0 :: frame (got.foldl p.onByte env) p.vars.length) →
      g'.get .rax = 0#64 →
      Ends X rest g' (num 0 :: num 0 :: frame (got.foldl p.onByte env) p.vars.length) out) :
    Ends X (Count.repeatLong .rax p.byte ++ rest) g
      (num got.length :: num (lowFirst got) :: frame env p.vars.length) out := by
  induction got generalizing env g with
  | nil => exact absurd rfl some
  | cons b bytes ih =>
    have shorter : bytes.length ≤ 8 := by simp at short; omega
    have small := lowFirst_small short
    have byte := byte_lt b
    have value : lowFirst (b :: bytes) = Bits.toNat b + 256 * lowFirst bytes := lowFirst_cons b bytes
    refine .repeatLong size fun tail again => ?_
    simp only [Machine.byte, nextByte, List.append_assoc, List.cons_append, List.nil_append]
    refine .pop rsp <| .pop (by simp [Table.get_set']) <| .movImm <| .movImm <|
      .divByte (n := lowFirst (b :: bytes)) (by unfold limit at small; omega) (by simp [Table.get_set'])
        (by simp [Table.get_set']) (by simp [Table.get_set']) ?_
    have quot : lowFirst (b :: bytes) / 256 = lowFirst bytes := by omega
    have rem : lowFirst (b :: bytes) % 256 = b.toNat := by omega
    rw [quot, rem]
    refine .push (w := num (lowFirst bytes)) (by simp [Table.get_set']) (by simp [Table.get_set']) (by simp [length_frame]; omega) ?_
    refine .movImm <| .alu <| .push (w := num bytes.length) ?_ (by simp [Table.get_set'])
      (by simp [length_frame]; omega) ?_
    · simp only [Table.get_set', if_pos rfl]
      simp only [show Gpr.rsi ≠ Gpr.rcx by decide, show Gpr.rsi ≠ Gpr.rdx by decide,
        show Gpr.rsi ≠ Gpr.rax by decide, show Gpr.rsi ≠ Gpr.rsp by decide, if_false, if_true]
      show num (b :: bytes).length - num 1 = num bytes.length
      rw [sub_num (by simp) (by simp [limit]; omega)]
      simp
    refine .mov <| .store (temps := [num bytes.length, num (lowFirst bytes)]) (w := b.toNat) c.some
      (by simp [Table.get_set']) (by simpa [Table.get_set', Bits.zext] using num_byte b) (by decide) fun g rsp => ?_
    refine .stmt c.step (c.withByte w b) rsp (by simp; omega) fun g rsp => ?_
    refine .pop rsp <| .push (w := num bytes.length) (by simp [Table.get_set']) (by simp [Table.get_set'])
      (by simp [length_frame]; omega) ?_
    have next : (b :: bytes).foldl p.onByte env = bytes.foldl p.onByte (p.onByte env b) := rfl
    rw [next] at k
    refine again _ _ _ (fun more => ?_) fun ended => ?_
    · have filled : bytes ≠ [] := by
        rintro rfl
        exact more (by simp [Table.get_set'])
      exact ih (Stmt.within c.step (c.withByte w b)) filled shorter (by simp [Table.get_set']) k
    · have empty : bytes = [] := by
        have : num bytes.length = 0#64 := by simpa [Table.get_set'] using ended
        rw [num_zero (by simp [limit]; omega)] at this
        exact List.eq_nil_of_length_eq_zero this
      subst empty
      exact k _ (by simp [Table.get_set', lowFirst]; rfl) (by simpa [Table.get_set'] using ended)

theorem Ends.loop {p : Machine} (c : p.Checked) {left past : List Byte} {fuel : Nat}
    (enough : left.length < fuel) (w : Within p.vars.length p.most env)
    (size : codeSize (Count.repeatLong .rax p.body) = codeSize (p.body ++ [test .rax]) + 6)
    (sizeByte : codeSize (Count.repeatLong .rax p.byte) = codeSize (p.byte ++ [test .rax]) + 6)
    (split : X.input = past ++ left)
    (rsp : g.get .rsp = pointer (frame env p.vars.length))
    (room : p.vars.length + 3 + (assemble p.step.code).length < X.file.length)
    (k : ∀ g', g'.get .rsp = pointer (frame (left.foldl p.onByte env) p.vars.length) →
      Ends X rest g' (frame (left.foldl p.onByte env) p.vars.length) (Did X.input [])) :
    Ends X (Count.repeatLong .rax p.body ++ rest) g (frame env p.vars.length) (Did past []) := by
  induction fuel generalizing left past env g with
  | zero => cases enough
  | succ fuel ih =>
    refine .repeatLong size fun tail again => ?_
    simp only [Machine.body, List.append_assoc]
    refine .readWord split rsp (by rw [length_frame]; omega) (fun ended g rsp rax => ?_)
      (fun got rest some short parts g rsp rax => ?_) fun _ _ rax => .refuse rax
    · subst ended
      refine .ifNegative (fun yes => absurd (rax ▸ yes) (by decide)) fun _ => ?_
      refine .ifNonzero (fun yes => (yes rax).elim) fun _ => ?_
      refine .pop rsp <| again _ _ _ (fun yes => (yes (by simp [Table.get_set', rax])).elim) fun _ => ?_
      rw [split, List.append_nil] at k
      exact k _ (by simp [Table.get_set'])
    · have small := lowFirst_small short
      have count : got.length < limit := by unfold limit; omega
      refine .ifNegative (fun yes => ?_) fun _ => ?_
      · replace yes : BitVec.msb (num got.length) = true := rax ▸ yes
        rw [BitVec.msb_eq_decide, toNat_num count] at yes
        unfold limit at count
        simp at yes
        omega
      refine .ifNonzero (fun _ => ?_) fun no => ?_
      rotate_left
      · rw [rax, num_zero count] at no
        exact absurd (List.eq_nil_of_length_eq_zero no) some
      simp only [List.append_assoc, List.cons_append, List.nil_append]
      refine .push rax rsp (by simp [length_frame]; omega) ?_
      refine .bytes c w sizeByte some short rfl (by omega) fun g rsp _ => ?_
      refine .pop rsp <| .movImm <| .pop (by simp [Table.get_set']) ?_
      refine again _ _ _ (fun _ => ?_) fun no => nomatch (by simpa [Table.get_set'] using no : 1#64 = 0#64)
      have fewer : rest.length < fuel := by
        have : got.length ≥ 1 := List.length_pos_iff.2 some
        rw [parts, List.length_append] at enough
        omega
      rw [parts, List.foldl_append] at k
      exact ih fewer (c.fold w got) (by rw [split, parts, List.append_assoc]) (by simp [Table.get_set']) k

theorem toBitVec_sub {a b : Nat} (ha : a < limit) (hb : b < limit) :
    ∃ n : Int64, n.toBitVec = num a - num b ∧ toString n = toString ((a : Int) - b) := by
  have shown : (Int64.ofInt ((a : Int) - b)).toInt = (a : Int) - b := by
    unfold limit at ha hb
    exact Int64.toInt_ofInt_of_le (by omega) (by omega)
  refine ⟨.ofInt ((a : Int) - b), ?_, ?_⟩
  · rw [Int64.toBitVec_ofInt]
    have int {n : Nat} (hn : n < limit) : BitVec.toInt (num n) = n := by
      rw [BitVec.toInt_eq_toNat_of_lt (by rw [toNat_num hn]; unfold limit at hn; omega), toNat_num hn]
    apply BitVec.eq_of_toInt_eq
    show _ = BitVec.toInt (num a - num b)
    rw [BitVec.toInt_sub, int ha, int hb, BitVec.toInt_ofInt]
  · generalize Int64.ofInt ((a : Int) - b) = n at shown ⊢
    rw [← shown]
    rfl

theorem Ends.machine {p : Machine} (c : p.Checked)
    (size : codeSize (Count.repeatLong .rax p.body) = codeSize (p.body ++ [test .rax]) + 6)
    (sizeByte : codeSize (Count.repeatLong .rax p.byte) = codeSize (p.byte ++ [test .rax]) + 6)
    (text : X.text = ascii s!"{p.run X.input}\n")
    (room : headerSize + (assemble p.code).length ≤ X.file.length) :
    Ends X p.code g [] (Did [] []) := by
  have pushes : (assemble (Machine.pushStart p.vars)).length ≥ p.vars.length := by
    generalize p.vars = vars
    induction vars with
    | nil => exact Nat.zero_le _
    | cons v vars ih =>
      rw [Machine.pushStart, List.flatMap_cons, assemble_append, List.length_append,
        List.length_cons]
      have : (assemble [Demo.movImm .rdx (.ofNat 64 v.1), Demo.push .rdx]).length ≥ 1 := by
        rw [show [Demo.movImm .rdx (.ofNat 64 v.1), Demo.push .rdx] =
          [Demo.movImm .rdx (.ofNat 64 v.1)] ++ [Demo.push .rdx] from rfl, assemble_append,
          List.length_append, show (assemble [Demo.push .rdx]).length = 1 by decide +kernel]
        omega
      rw [Machine.pushStart] at ih
      omega
  have inner : (assemble (Count.repeatLong .rax p.body)).length ≥ (assemble p.step.code).length := by
    simp only [Count.repeatLong, Machine.body, Machine.byte, Count.ifNonzero, assemble_append, List.length_append]
    omega
  simp only [Machine.code, print, List.append_assoc, assemble_append, List.length_append,
    headerSize] at room ⊢
  refine .movImm <| .pushStart (done := []) (more := p.vars) rfl (by simp; omega) fun g rsp => ?_
  refine .loop c (fuel := X.input.length + 1) (Nat.lt_succ_self _) c.start size sizeByte rfl rsp (by omega)
    fun g rsp => ?_
  have w := c.fold c.start X.input
  refine .stmt (temps := []) c.finish w rsp (by simp; omega) fun g rsp => ?_
  replace w := Stmt.within c.finish w
  refine .expr (temps := []) c.minus w rsp (by simp [length_frame]; omega) fun g rsp minus => ?_
  refine .push minus rsp (by simp [length_frame]; omega) ?_
  refine .expr (temps := [_]) c.plus w rfl (by simp [length_frame]; omega) fun g rsp plus => ?_
  refine .pop rsp <| .alu <| .movImm <| .forget ?_
  have ⟨n, value, shown⟩ := toBitVec_sub (p.plus.small c.plus w) (p.minus.small c.minus w)
  refine .pushChar (c := '\n') rfl (by simp; omega) <| .pushNumber (n := n)
    ?_ rfl (by simp; omega) fun g rsp => ?_
  · erw [plus]
    exact value.symm
  rw [← List.map_singleton, ← List.map_append] at rsp ⊢
  refine .printStack (by simp) rsp ?_ fun g => .exit (rest := []) fun trace did => ?_
  rotate_left
  · have none : trace.any failedRead = false := by
      have good := did.2.2.2
      rw [List.all_eq_true] at good
      exact List.any_eq_false.2 fun e held => by simpa using good e held
    show AnswersOrRefuses _ _ _ _
    rw [AnswersOrRefuses, if_neg (ne_true_of_eq_false none)]
    exact ⟨did.1, did.2.1, did.2.2.1, rfl⟩
  rw [text, Machine.run]
  simp only [toString] at shown ⊢
  simp [shown, ascii, word, Bits.zext]

/-- A file whose code runs as the logic says, from the start of the program, answers its input. -/
theorem answers {code : Code} {file input : List Byte} {text : String}
    (is : header (headerSize + (assemble code).length) ++ assemble code = file)
    (small : fits file.length) (encodable : code.all encodes = true)
    (runs : ∀ X : Setting, X.file = file → X.input = input → X.text = ascii text →
      ∀ g, Ends X code g [] (Did [] [])) :
    AnswersWhenRun file input text := by
  rintro h launch ⟨good, valid, reads, writes, exits, opened, output⟩
  have size : file.length = headerSize + (assemble code).length := is ▸ List.length_append
  have parsed := parse_image (congrArg File.ofList is.symm) size.symm (size ▸ small)
  have ok : loadable (.ofList file) launch = true := by rw [loadable, parsed, valid]; rfl
  refine ⟨(startExists _ _ _ _ _ 1#64 input good ok (by decide) rfl).imp fun _ => And.left, ?_⟩
  rintro ⟨s, world, _⟩ ⟨⟨⟨⟨g, _, _⟩, _, pages, _⟩, l, rfl, wellFormed⟩, started, ⟨⟩⟩
  obtain rfl : world = input := started
  obtain rfl : File.ofList file = g := l.parsed.1.symm
  cases parsed.symm.trans l.parsed.2
  cases l.interpreter.static rfl
  cases l.placed.2 rfl
  have apart := wellFormed.spaceApart rfl
  simp only [fits, base, stackSize, stackTop, ELF_ET_DYN_BASE, pageBytes] at small
  refine Halts.total (X := ⟨h.config, .alone, _, file, by omega, world, ascii text⟩) ?_
    pages.space.footprint_valid (ProcessImage.alone _ world) ProcessImage.ready l.regs.plain
    (ProcessImage.plain ⟨writes, exits⟩ output)
  have entry : 0 + (base + headerSize) = base + file.length - (assemble code).length := by omega
  rw [intRegs, l.regs.rip.trans (congrArg _ entry)]
  refine runs _ rfl rfl rfl _ ⟨⟨_, is⟩, encodable⟩ _ _
    ⟨apart, ?_, ⟨.replicate (8 * file.length) 0#8, by simp, fun kind use => ?_⟩, ⟨rfl, rfl, rfl, rfl⟩,
      ⟨⟨reads, ?_⟩, ?_⟩⟩
  · refine l.holds (la := base) apart rfl (.head _) rfl rfl fun k b found => ?_
    have ⟨within, _⟩ := List.getElem?_eq_some_iff.1 found
    exact ⟨covers_offset within, (code_byte within).trans (by simp [get_ofList, found])⟩
  · refine l.holds apart rfl (.tail _ (.head _)) rfl ?_ fun k b found => ?_
    · rcases use with _ | ⟨_, _ | ⟨_, ⟨⟩⟩⟩ <;> rfl
    have ⟨within, value⟩ := List.getElem?_eq_some_iff.1 found
    simp only [List.flatMap_nil, List.append_nil, List.length_replicate,
      List.getElem_replicate] at within value
    refine ⟨?_, value⟩
    simp only [Elf.Segment.contains, Elf.Segment.pageStart, Elf.Segment.pageEnd, stackSegment,
      stackSize, stackTop, ELF_ET_DYN_BASE, pageBytes,
      Bool.and_eq_true, leb_iff, ltb_iff, File.ofList]
    omega
  · exact ProcessImage.has opened (by decide)
  · intro la low high
    have ⟨frame, mapped, _⟩ := l.segments _ la (.tail _ (.head _)) (by
      simp only [Elf.Segment.contains, Elf.Segment.pageStart, Elf.Segment.pageEnd, stackSegment,
        stackSize, stackTop, ELF_ET_DYN_BASE, pageBytes,
        Bool.and_eq_true, leb_iff, ltb_iff, File.ofList] at low high ⊢
      omega)
    rw [Nat.zero_add] at mapped
    show (pages.get (la / pageBytes)).any _ = false
    rw [show pages.get (la / pageBytes) = _ from mapped]
    rfl

/-- **The compiler is correct.** Take any program that `compile` accepts and any input. Then every
fair run of the file with that input in which no read fails reads all of it, prints `p.run input` and
a newline, writes nothing else and exits with zero. A run in which a read fails prints nothing and
exits with one. -/
theorem compile_correct (p : Machine) (file input : List Byte) (made : p.compile = some file) :
    AnswersWhenRun file input s!"{p.run input}\n" := by
  rw [Machine.compile] at made
  split at made
  case isFalse => cases made
  case isTrue checks =>
  simp only [Bool.and_eq_true, leb_iff, Machine.encodable, beq_iff_eq] at checks
  obtain ⟨⟨ok, ⟨encodable, size⟩, sizeByte⟩, small⟩ := checks
  have is := Option.some.inj made
  rw [is] at small
  refine answers is small encodable fun X same from_ shown g => ?_
  subst from_
  exact .machine (Machine.checked ok) size sizeByte shown
    (Nat.le_of_eq (by rw [same, ← is, elf, List.length_append]; rfl))

end X86.Count
