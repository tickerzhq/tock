All 12 theorems are true, so none are left out. I had no tools here, so I haven't compiled this against Lean 4.33.1. The `first | …` alternatives are there in case lemma names or literal reduction differ between versions.

```lean
theorem run_eq (s : String) (cs : List Char) (l : List Int)
    (h : s = String.ofList cs) : run s l = exec cs l := by
  subst h
  have h2 : (String.ofList cs).toList = cs := by simp
  unfold run
  rw [h2]

theorem insertSorted_perm (x : Int) (l : List Int) :
    (insertSorted x l).Perm (x :: l) := by
  induction l with
  | nil => exact List.Perm.refl _
  | cons y ys ih =>
    simp only [insertSorted]
    split
    · exact List.Perm.refl _
    · exact (List.Perm.cons y ih).trans (List.Perm.swap x y ys)

theorem insertSorted_sorted (x : Int) (l : List Int) :
    l.Pairwise (fun a b : Int => a ≤ b) →
    (insertSorted x l).Pairwise (fun a b : Int => a ≤ b) := by
  induction l with
  | nil => intro _; simp [insertSorted]
  | cons y ys ih =>
    intro h
    have h' := List.pairwise_cons.mp h
    simp only [insertSorted]
    split
    · rename_i hxy
      refine List.pairwise_cons.mpr ⟨?_, h⟩
      intro z hz
      show x ≤ z
      rcases List.mem_cons.mp hz with e | m
      · omega
      · have h3 : y ≤ z := h'.1 z m
        omega
    · rename_i hxy
      refine List.pairwise_cons.mpr ⟨?_, ih h'.2⟩
      intro z hz
      have hz' := (insertSorted_perm x ys).mem_iff.mp hz
      show y ≤ z
      rcases List.mem_cons.mp hz' with e | m
      · omega
      · exact h'.1 z m

theorem sortAsc_perm (l : List Int) : (sortAsc l).Perm l := by
  induction l with
  | nil => exact List.Perm.refl _
  | cons x xs ih =>
    simp only [sortAsc]
    exact (insertSorted_perm x (sortAsc xs)).trans (List.Perm.cons x ih)

theorem sortAsc_sorted (l : List Int) :
    (sortAsc l).Pairwise (fun a b : Int => a ≤ b) := by
  induction l with
  | nil => simp [sortAsc]
  | cons x xs ih =>
    simp only [sortAsc]
    exact insertSorted_sorted x _ ih

theorem sorted_unique : ∀ (l₁ l₂ : List Int),
    l₁.Pairwise (fun a b : Int => a ≤ b) →
    l₂.Pairwise (fun a b : Int => a ≤ b) → l₁.Perm l₂ → l₁ = l₂
  | [], l₂, _, _, p => by
    have h := p.length_eq
    cases l₂ with
    | nil => rfl
    | cons b t => simp at h
  | a :: t₁, [], _, _, p => by
    have h := p.length_eq
    simp at h
  | a :: t₁, b :: t₂, h1, h2, p => by
    have ha : a ∈ b :: t₂ := p.mem_iff.mp (by simp)
    have hb : b ∈ a :: t₁ := p.mem_iff.mpr (by simp)
    have h1' := List.pairwise_cons.mp h1
    have h2' := List.pairwise_cons.mp h2
    have hab : a = b := by
      rcases List.mem_cons.mp ha with h | h
      · exact h
      · rcases List.mem_cons.mp hb with h' | h'
        · exact h'.symm
        · have h3 : a ≤ b := h1'.1 b h'
          have h4 : b ≤ a := h2'.1 a h
          omega
    subst hab
    have p' : t₁.Perm t₂ := by
      first
        | exact List.Perm.cons_inv p
        | exact (List.perm_cons _).mp p
    have e := sorted_unique t₁ t₂ h1'.2 h2'.2 p'
    rw [e]

theorem sortAsc_eq (l : List Int) :
    sortAsc l = l.mergeSort (fun a b => decide (a ≤ b)) := by
  have ht : ∀ a b c : Int, decide (a ≤ b) = true → decide (b ≤ c) = true →
      decide (a ≤ c) = true := by
    intro a b c h1 h2
    simp only [decide_eq_true_eq] at h1 h2 ⊢
    omega
  have hto : ∀ a b : Int, (decide (a ≤ b) || decide (b ≤ a)) = true := by
    intro a b
    simp only [Bool.or_eq_true, decide_eq_true_eq]
    omega
  have hs : (l.mergeSort (fun a b => decide (a ≤ b))).Pairwise
      (fun a b : Int => decide (a ≤ b) = true) := by
    first
      | exact List.pairwise_mergeSort ht hto l
      | exact List.sorted_mergeSort ht hto l
  have hs' : (l.mergeSort (fun a b => decide (a ≤ b))).Pairwise
      (fun a b : Int => a ≤ b) := by
    refine List.Pairwise.imp ?_ hs
    intro a b h
    exact of_decide_eq_true h
  exact sorted_unique _ _ (sortAsc_sorted l) hs'
    ((sortAsc_perm l).trans (List.mergeSort_perm l _).symm)

theorem sort_neg (l : List Int) :
    sortAsc (l.map (fun x => 0 - x)) = ((sortAsc l).map (fun x => 0 - x)).reverse := by
  apply sorted_unique
  · exact sortAsc_sorted _
  · rw [List.pairwise_reverse, List.pairwise_map]
    refine List.Pairwise.imp ?_ (sortAsc_sorted l)
    intro a b h
    have h' : a ≤ b := h
    show 0 - b ≤ 0 - a
    omega
  · exact (sortAsc_perm _).trans
      (((sortAsc_perm l).map (fun x => 0 - x)).symm.trans (List.reverse_perm _).symm)

theorem sq_drop_neg (S : List Int) :
    ((S.map (fun x => 0 - x)).drop 1).map (fun x => x * x)
      = (S.drop 1).map (fun x => x * x) := by
  cases S with
  | nil => rfl
  | cons a t =>
    show (t.map (fun x : Int => 0 - x)).map (fun x : Int => x * x)
      = t.map (fun x : Int => x * x)
    rw [List.map_map]
    apply List.map_congr_left
    intro x _
    show (0 - x) * (0 - x) = x * x
    rw [Int.zero_sub, Int.neg_mul_neg]

theorem q1 : ∀ l : List Int, run "□∑" l = refQ1 l := by
  intro l
  rw [run_eq "□∑" ['□', '∑'] l (by first | rfl | decide | decide +kernel)]
  simp only [exec, refQ1, ref_sum, ref_sq] <;> rfl

theorem q2 : ∀ l : List Int, run "-↗" l = refQ2 l := by
  intro l
  rw [run_eq "-↗" ['-', '↗'] l (by first | rfl | decide | decide +kernel)]
  simp only [exec, refQ2, ref_sort, ref_neg, sortAsc_eq] <;> rfl

theorem q3 : ∀ l : List Int, run "⇄←" l = refQ3 l := by
  intro l
  rw [run_eq "⇄←" ['⇄', '←'] l (by first | rfl | decide | decide +kernel)]
  simp only [exec, refQ3, ref_tail, ref_rev] <;> rfl

theorem q4 : ∀ l : List Int, run "?%#" l = refQ4 l := by
  intro l
  rw [run_eq "?%#" ['?', '%', '#'] l (by first | rfl | decide | decide +kernel)]
  simp only [exec, refQ4, ref_len, ref_even] <;> rfl

theorem q5 : ∀ l : List Int, run "?>□∑" l = refQ5 l := by
  intro l
  rw [run_eq "?>□∑" ['?', '>', '□', '∑'] l (by first | rfl | decide | decide +kernel)]
  simp only [exec, refQ5, ref_sum, ref_sq, ref_pos] <;> rfl

theorem q6 : ∀ l : List Int, run "↗⇄←" l = refQ6 l := by
  intro l
  rw [run_eq "↗⇄←" ['↗', '⇄', '←'] l (by first | rfl | decide | decide +kernel)]
  simp only [exec, refQ6, ref_tail, ref_rev, ref_sort, sortAsc_eq] <;> rfl

theorem q7 : ∀ l : List Int, run "-?>#" l = refQ7 l := by
  intro l
  rw [run_eq "-?>#" ['-', '?', '>', '#'] l (by first | rfl | decide | decide +kernel)]
  simp only [exec, refQ7, ref_len, ref_pos, ref_neg] <;> rfl

theorem q8 : ∀ l : List Int, run "⇄*+" l = refQ8 l := by
  intro l
  rw [run_eq "⇄*+" ['⇄', '*', '+'] l (by first | rfl | decide | decide +kernel)]
  simp only [exec, refQ8, ref_rev, ref_inc, ref_dbl, List.map_reverse] <;> rfl

theorem q9 : ∀ l : List Int, run "?%⇄*+" l = refQ9 l := by
  intro l
  rw [run_eq "?%⇄*+" ['?', '%', '⇄', '*', '+'] l
    (by first | rfl | decide | decide +kernel)]
  simp only [exec, refQ9, ref_rev, ref_inc, ref_dbl, ref_even, List.map_reverse] <;> rfl

theorem q10 : ∀ l : List Int, run "□+?%∑" l = refQ10 l := by
  intro l
  rw [run_eq "□+?%∑" ['□', '+', '?', '%', '∑'] l
    (by first | rfl | decide | decide +kernel)]
  simp only [exec, refQ10, ref_sum, ref_even, ref_inc, ref_sq] <;> rfl

theorem q11 : ∀ l : List Int, run "↗⇄←□" l = refQ11 l := by
  intro l
  rw [run_eq "↗⇄←□" ['↗', '⇄', '←', '□'] l
    (by first | rfl | decide | decide +kernel)]
  simp only [exec, refQ11, ref_sq, ref_tail, ref_sort, ref_neg, ← sortAsc_eq,
    sort_neg, ← List.map_reverse, sq_drop_neg] <;> rfl

theorem q12 : ∀ l : List Int, run "←?>+□∑" l = refQ12 l := by
  intro l
  rw [run_eq "←?>+□∑" ['←', '?', '>', '+', '□', '∑'] l
    (by first | rfl | decide | decide +kernel)]
  simp only [exec, refQ12, ref_sum, ref_sq, ref_inc, ref_pos, ref_tail] <;> rfl
```