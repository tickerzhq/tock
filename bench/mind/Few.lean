/-!
# What k bits can carry

One model's thought becomes a message `m < N`; the other model gets the message and nothing else. Whatever either model does,
these hold. They are about counting, so they cover every model, every way of reading a state and every way of writing one.
-/
namespace Few

/-- A listener that gets only the message can answer in at most `N` different ways, over all requests there could be. -/
theorem few_answers {α β : Type} (send : α → Nat) (hear : Nat → β) (N : Nat) (small : ∀ a, send a < N)
    (answers : List β) (different : answers.Nodup) (given : ∀ b ∈ answers, ∃ a, hear (send a) = b) : answers.length ≤ N := by
  have sub : ∀ b ∈ answers, b ∈ (List.range N).map hear := by
    intro b hb
    obtain ⟨a, rfl⟩ := given b hb
    exact List.mem_map.mpr ⟨send a, List.mem_range.mpr (small a), rfl⟩
  simpa using different.length_le_of_subset sub

/-- One of `S` secrets, all as likely, sent in one message: the best anyone can do is to get `N` of them right. -/
theorem few_secrets (send : Nat → Nat) (guess : Nat → Nat) (N S : Nat) (small : ∀ s, send s < N) :
    ((List.range S).filter fun s => guess (send s) == s).length ≤ N := by
  have nodup : ((List.range S).filter fun s => guess (send s) == s).Nodup := List.nodup_range.filter _
  have sub : ∀ s ∈ (List.range S).filter (fun s => guess (send s) == s), s ∈ (List.range N).map guess := by
    intro s hs
    have := (List.mem_filter.mp hs).2
    exact List.mem_map.mpr ⟨send s, List.mem_range.mpr (small s), by simpa using this⟩
  simpa using nodup.length_le_of_subset sub

/-- `n` messages, one after another, are one message below `N ^ n`. -/
def packed (N : Nat) : List Nat → Nat
  | [] => 0
  | m :: ms => m + N * packed N ms

theorem packed_lt (N : Nat) : ∀ ms : List Nat, (∀ m ∈ ms, m < N) → packed N ms < N ^ ms.length
  | [], _ => by simp [packed]
  | m :: ms, h => by
    have hm := h m (by simp)
    have ih := packed_lt N ms fun x hx => h x (by simp [hx])
    have : N * (packed N ms + 1) ≤ N * N ^ ms.length := Nat.mul_le_mul_left N ih
    simp only [packed, List.length_cons, Nat.pow_succ]
    rw [Nat.mul_comm (N ^ ms.length) N]
    rw [Nat.mul_add] at this
    omega

theorem packed_injective (N : Nat) : ∀ a b : List Nat, a.length = b.length → (∀ m ∈ a, m < N) → (∀ m ∈ b, m < N) →
    packed N a = packed N b → a = b
  | [], [], _, _, _, _ => rfl
  | x :: xs, y :: ys, hl, ha, hb, h => by
    have hx := ha x (by simp); have hy := hb y (by simp)
    simp only [packed] at h
    have e1 : x = y := by
      have := congrArg (· % N) h
      simpa [Nat.add_mul_mod_self_left, Nat.mod_eq_of_lt hx, Nat.mod_eq_of_lt hy] using this
    subst e1
    have hN : 0 < N := by omega
    have e2 : packed N xs = packed N ys := Nat.eq_of_mul_eq_mul_left hN (by omega)
    rw [packed_injective N xs ys (by simpa using hl) (fun m hm => ha m (by simp [hm])) (fun m hm => hb m (by simp [hm])) e2]

/-- The same limit for a whole conversation: `n` messages about one of `S` secrets give away at most `N ^ n` of them. -/
theorem few_secrets_in_a_talk (send : Nat → List Nat) (guess : List Nat → Nat) (N n S : Nat) (long : ∀ s, (send s).length = n)
    (small : ∀ s, ∀ m ∈ send s, m < N) : ((List.range S).filter fun s => guess (send s) == s).length ≤ N ^ n := by
  let right := (List.range S).filter fun s => guess (send s) == s
  have nodup : right.Nodup := List.nodup_range.filter _
  have inj : (right.map fun s => packed N (send s)).Nodup := by
    rw [List.nodup_iff_pairwise_ne, List.pairwise_map]
    refine List.Pairwise.imp_of_mem ?_ (List.nodup_iff_pairwise_ne.mp nodup)
    intro a b ha hb hne h
    have ga : guess (send a) = a := by simpa using (List.mem_filter.mp ha).2
    have gb : guess (send b) = b := by simpa using (List.mem_filter.mp hb).2
    have := packed_injective N (send a) (send b) (by rw [long, long]) (small a) (small b) h
    exact hne (by rw [← ga, ← gb, this])
  have sub : ∀ x ∈ right.map fun s => packed N (send s), x ∈ List.range (N ^ n) := by
    intro x hx
    obtain ⟨s, _, rfl⟩ := List.mem_map.mp hx
    have := packed_lt N (send s) (small s)
    rw [long] at this
    exact List.mem_range.mpr this
  simpa [right] using inj.length_le_of_subset sub

end Few
#print axioms Few.few_answers
#print axioms Few.few_secrets
#print axioms Few.few_secrets_in_a_talk
