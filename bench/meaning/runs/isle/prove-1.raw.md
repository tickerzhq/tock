I haven't compiled this: I have no tools here. All 12 theorems appear true, so none is left out. A few steps use `first | ... | ...` fallbacks in case a core lemma name or a string-literal reduction differs in 4.33.1.

```lean
theorem run_of (p : String) (cs : List Char) (h : p.toList = cs) (l : List Int) :
    run p l = runChars cs l := by
  unfold run
  rw [h]

theorem lits :
    "^∑".toList = ['^', '∑'] ∧
    "~↗".toList = ['~', '↗'] ∧
    "⇄✂".toList = ['⇄', '✂'] ∧
    "%#".toList = ['%', '#'] ∧
    ">^∑".toList = ['>', '^', '∑'] ∧
    "↗⇄✂".toList = ['↗', '⇄', '✂'] ∧
    "~>#".toList = ['~', '>', '#'] ∧
    "⇄×+".toList = ['⇄', '×', '+'] ∧
    "%⇄×+".toList = ['%', '⇄', '×', '+'] ∧
    "^+%∑".toList = ['^', '+', '%', '∑'] ∧
    "↗⇄✂^".toList = ['↗', '⇄', '✂', '^'] ∧
    "✂>+^∑".toList = ['✂', '>', '+', '^', '∑'] := by
  refine ⟨?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩ <;>
    first
    | exact String.toList_ofList
    | exact String.toList_ofList _
    | (simp; done)
    | decide
    | rfl

theorem s_inc (l : List Int) : step '+' l = l.map (fun x => x + 1) := by
  first | (simp [step]; done) | rfl
theorem s_dbl (l : List Int) : step '×' l = l.map (fun x => x * 2) := by
  first | (simp [step]; done) | rfl
theorem s_neg (l : List Int) : step '~' l = l.map (fun x => -x) := by
  first | (simp [step]; done) | rfl
theorem s_sq (l : List Int) : step '^' l = l.map (fun x => x * x) := by
  first | (simp [step]; done) | rfl
theorem s_pos (l : List Int) : step '>' l = l.filter (fun x => decide (x > 0)) := by
  first | (simp [step]; done) | rfl
theorem s_even (l : List Int) : step '%' l = l.filter (fun x => decide (x % 2 = 0)) := by
  first | (simp [step]; done) | rfl
theorem s_sort (l : List Int) : step '↗' l = sortUp l := by
  first | (simp [step]; done) | rfl
theorem s_rev (l : List Int) : step '⇄' l = l.reverse := by
  first | (simp [step]; done) | rfl
theorem s_tail (l : List Int) : step '✂' l = l.drop 1 := by
  first | (simp [step]; done) | rfl
theorem s_sum (l : List Int) : step '∑' l = [total l] := by
  first | (simp [step]; done) | rfl
theorem s_len (l : List Int) : step '#' l = [Int.ofNat l.length] := by
  first | (simp [step]; done) | rfl

theorem foldl_total (l : List Int) : ∀ a : Int, l.foldl (· + ·) a = a + total l := by
  induction l with
  | nil => intro a; simp [total]
  | cons x xs ih =>
    intro a
    simp only [List.foldl_cons, total, ih]
    omega

theorem ref_sum_eq (l : List Int) : ref_sum l = [total l] := by
  simp only [ref_sum, foldl_total, Int.zero_add]

theorem ref_len_eq (l : List Int) : ref_len l = [Int.ofNat l.length] := rfl

theorem ref_neg_eq (l : List Int) : ref_neg l = l.map (fun x => -x) := by
  unfold ref_neg
  apply List.map_congr_left
  intro a _
  show 0 - a = -a
  omega

theorem ref_even_eq (l : List Int) :
    ref_even l = l.filter (fun x => decide (x % 2 = 0)) := by
  unfold ref_even
  apply List.filter_congr
  intro a _
  show (a % 2 == 0) = decide (a % 2 = 0)
  first
  | rfl
  | (rw [Bool.eq_iff_iff]; simp)

theorem insert_perm (x : Int) (l : List Int) : (insertSorted x l).Perm (x :: l) := by
  induction l with
  | nil => exact List.Perm.refl _
  | cons y ys ih =>
    simp only [insertSorted]
    split
    · exact List.Perm.refl _
    · exact (ih.cons y).trans (List.Perm.swap x y ys)

theorem insert_pw (x : Int) (l : List Int)
    (h : l.Pairwise (fun a b : Int => a ≤ b)) :
    (insertSorted x l).Pairwise (fun a b : Int => a ≤ b) := by
  induction l with
  | nil => simp [insertSorted]
  | cons y ys ih =>
    have h' := List.pairwise_cons.1 h
    simp only [insertSorted]
    split
    · rename_i hxy
      refine List.pairwise_cons.2 ⟨fun a ha => ?_, h⟩
      show x ≤ a
      rcases List.mem_cons.1 ha with e | hm
      · rw [e]; exact hxy
      · have h2 : y ≤ a := h'.1 a hm
        exact Int.le_trans hxy h2
    · rename_i hxy
      refine List.pairwise_cons.2 ⟨fun a ha => ?_, ih h'.2⟩
      show y ≤ a
      have hm := (insert_perm x ys).mem_iff.1 ha
      rcases List.mem_cons.1 hm with e | hm
      · omega
      · exact h'.1 a hm

theorem sortUp_perm (l : List Int) : (sortUp l).Perm l := by
  induction l with
  | nil => exact List.Perm.refl _
  | cons x xs ih =>
    simp only [sortUp]
    exact (insert_perm x (sortUp xs)).trans (ih.cons x)

theorem sortUp_pw (l : List Int) : (sortUp l).Pairwise (fun a b : Int => a ≤ b) := by
  induction l with
  | nil => simp [sortUp]
  | cons x xs ih =>
    simp only [sortUp]
    exact insert_pw x _ ih

theorem sorted_uniq (a : List Int) : ∀ b : List Int,
    a.Pairwise (fun a b : Int => a ≤ b) → b.Pairwise (fun a b : Int => a ≤ b) →
    a.Perm b → a = b := by
  induction a with
  | nil =>
    intro b _ _ h
    cases b with
    | nil => rfl
    | cons y ys =>
      have := h.length_eq
      simp at this
  | cons x xs ih =>
    intro b ha hb h
    cases b with
    | nil =>
      have := h.length_eq
      simp at this
    | cons y ys =>
      have ha' := List.pairwise_cons.1 ha
      have hb' := List.pairwise_cons.1 hb
      have hx : x ∈ y :: ys := h.mem_iff.1 (List.mem_cons.2 (Or.inl rfl))
      have hy : y ∈ x :: xs := h.mem_iff.2 (List.mem_cons.2 (Or.inl rfl))
      have e : x = y := by
        rcases List.mem_cons.1 hx with e | hx
        · exact e
        · rcases List.mem_cons.1 hy with e | hy
          · exact e.symm
          · have h1 : y ≤ x := hb'.1 x hx
            have h2 : x ≤ y := ha'.1 y hy
            omega
      subst e
      have hp : xs.Perm ys := by
        first
        | exact (List.perm_cons x).1 h
        | exact h.cons_inv
      rw [ih ys ha'.2 hb'.2 hp]

theorem ms_pw (l : List Int) :
    (l.mergeSort (fun a b : Int => decide (a ≤ b))).Pairwise (fun a b : Int => a ≤ b) := by
  have ht : ∀ a b c : Int, decide (a ≤ b) = true → decide (b ≤ c) = true →
      decide (a ≤ c) = true := by
    intro a b c h1 h2
    simp only [decide_eq_true_eq] at h1 h2 ⊢
    omega
  have ho : ∀ a b : Int, (decide (a ≤ b) || decide (b ≤ a)) = true := by
    intro a b
    rcases Int.le_total a b with h | h <;> simp [h]
  have h : (l.mergeSort (fun a b : Int => decide (a ≤ b))).Pairwise
      (fun a b : Int => decide (a ≤ b) = true) := by
    first
    | exact List.pairwise_mergeSort (le := fun a b : Int => decide (a ≤ b)) ht ho l
    | exact List.sorted_mergeSort (le := fun a b : Int => decide (a ≤ b)) ht ho l
  exact h.imp (fun h => of_decide_eq_true h)

theorem ref_sort_eq (l : List Int) : ref_sort l = sortUp l := by
  unfold ref_sort
  exact sorted_uniq _ _ (ms_pw l) (sortUp_pw l)
    ((List.mergeSort_perm l _).trans (sortUp_perm l).symm)

theorem sort_neg (l : List Int) :
    sortUp (l.map (fun x => -x)) = (sortUp l).reverse.map (fun x => -x) := by
  apply sorted_uniq
  · exact sortUp_pw _
  · rw [List.pairwise_map, List.pairwise_reverse]
    exact (sortUp_pw l).imp (fun h => Int.neg_le_neg h)
  · exact (sortUp_perm _).trans
      (((List.reverse_perm (sortUp l)).trans (sortUp_perm l)).map _).symm

theorem q1 : ∀ l : List Int, run "^∑" l = refQ1 l := by
  intro l
  rw [run_of _ _ lits.1]
  simp only [runChars, s_sq, s_sum, refQ1, ref_sum_eq, ref_sq]

theorem q2 : ∀ l : List Int, run "~↗" l = refQ2 l := by
  intro l
  rw [run_of _ _ lits.2.1]
  simp only [runChars, s_neg, s_sort, refQ2, ref_sort_eq, ref_neg_eq]

theorem q3 : ∀ l : List Int, run "⇄✂" l = refQ3 l := by
  intro l
  rw [run_of _ _ lits.2.2.1]
  simp only [runChars, s_rev, s_tail, refQ3, ref_tail, ref_rev]

theorem q4 : ∀ l : List Int, run "%#" l = refQ4 l := by
  intro l
  rw [run_of _ _ lits.2.2.2.1]
  simp only [runChars, s_even, s_len, refQ4, ref_len_eq, ref_even_eq]

theorem q5 : ∀ l : List Int, run ">^∑" l = refQ5 l := by
  intro l
  rw [run_of _ _ lits.2.2.2.2.1]
  simp only [runChars, s_pos, s_sq, s_sum, refQ5, ref_sum_eq, ref_sq, ref_pos]

theorem q6 : ∀ l : List Int, run "↗⇄✂" l = refQ6 l := by
  intro l
  rw [run_of _ _ lits.2.2.2.2.2.1]
  simp only [runChars, s_sort, s_rev, s_tail, refQ6, ref_sort_eq, ref_tail, ref_rev]

theorem q7 : ∀ l : List Int, run "~>#" l = refQ7 l := by
  intro l
  rw [run_of _ _ lits.2.2.2.2.2.2.1]
  simp only [runChars, s_neg, s_pos, s_len, refQ7, ref_len_eq, ref_pos, ref_neg_eq]

theorem q8 : ∀ l : List Int, run "⇄×+" l = refQ8 l := by
  intro l
  rw [run_of _ _ lits.2.2.2.2.2.2.2.1]
  simp only [runChars, s_rev, s_dbl, s_inc, refQ8, ref_rev, ref_inc, ref_dbl,
    List.map_reverse]

theorem q9 : ∀ l : List Int, run "%⇄×+" l = refQ9 l := by
  intro l
  rw [run_of _ _ lits.2.2.2.2.2.2.2.2.1]
  simp only [runChars, s_even, s_rev, s_dbl, s_inc, refQ9, ref_rev, ref_inc, ref_dbl,
    ref_even_eq, List.map_reverse]

theorem q10 : ∀ l : List Int, run "^+%∑" l = refQ10 l := by
  intro l
  rw [run_of _ _ lits.2.2.2.2.2.2.2.2.2.1]
  simp only [runChars, s_sq, s_inc, s_even, s_sum, refQ10, ref_sum_eq, ref_even_eq,
    ref_inc, ref_sq]

theorem q11 : ∀ l : List Int, run "↗⇄✂^" l = refQ11 l := by
  intro l
  rw [run_of _ _ lits.2.2.2.2.2.2.2.2.2.2.1]
  simp only [runChars, s_sort, s_rev, s_tail, s_sq, refQ11, ref_sq, ref_tail,
    ref_sort_eq, ref_neg_eq, sort_neg]
  rw [← List.map_drop, List.map_map]
  apply List.map_congr_left
  intro a _
  show a * a = (-a) * (-a)
  rw [Int.neg_mul_neg]

theorem q12 : ∀ l : List Int, run "✂>+^∑" l = refQ12 l := by
  intro l
  rw [run_of _ _ lits.2.2.2.2.2.2.2.2.2.2.2]
  simp only [runChars, s_tail, s_pos, s_inc, s_sq, s_sum, refQ12, ref_sum_eq, ref_sq,
    ref_inc, ref_pos, ref_tail]
```