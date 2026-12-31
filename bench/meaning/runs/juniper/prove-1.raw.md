I haven't compiled this. All 12 statements are provable, so none are left out. The main work is showing that `sortAsc` agrees with `mergeSort`, because two sorted permutations of the same list are equal. q11 also uses the fact that sorting a negated list gives the reversed, negated sort.

```lean
theorem run_eq (p : String) (cs : List Char) (h : p.toList = cs) (l : List Int) :
    run p l = cs.foldl step l := by
  unfold run
  rw [h]

theorem uniq_sorted (a : List Int) : ∀ b : List Int,
    a.Pairwise (fun x y => x ≤ y) → b.Pairwise (fun x y => x ≤ y) → a.Perm b → a = b := by
  induction a with
  | nil =>
    intro b _ _ h
    have hl := h.length_eq
    cases b with
    | nil => rfl
    | cons y ys => simp at hl
  | cons x xs ih =>
    intro b ha hb h
    cases b with
    | nil =>
      have hl := h.length_eq
      simp at hl
    | cons y ys =>
      have hx : x ∈ y :: ys := h.mem_iff.mp (by simp)
      have hy : y ∈ x :: xs := h.mem_iff.mpr (by simp)
      have ha' := List.pairwise_cons.mp ha
      have hb' := List.pairwise_cons.mp hb
      have e : x = y := by
        rcases List.mem_cons.mp hx with h1 | h1
        · exact h1
        · rcases List.mem_cons.mp hy with h2 | h2
          · exact h2.symm
          · have h3 : x ≤ y := ha'.1 y h2
            have h4 : y ≤ x := hb'.1 x h1
            omega
      subst e
      have hp : xs.Perm ys := by
        first
          | exact (List.perm_cons _).mp h
          | exact List.Perm.cons_inv h
      rw [ih ys ha'.2 hb'.2 hp]

theorem insertAsc_perm (x : Int) (l : List Int) : (insertAsc x l).Perm (x :: l) := by
  induction l with
  | nil => exact List.Perm.refl _
  | cons y ys ih =>
    simp only [insertAsc]
    split
    · exact List.Perm.refl _
    · exact (List.Perm.cons y ih).trans (List.Perm.swap x y ys)

theorem insertAsc_sorted (x : Int) (l : List Int)
    (h : l.Pairwise (fun x y => x ≤ y)) :
    (insertAsc x l).Pairwise (fun x y => x ≤ y) := by
  induction l with
  | nil => simp [insertAsc]
  | cons y ys ih =>
    have h' := List.pairwise_cons.mp h
    simp only [insertAsc]
    split
    · rename_i hxy
      refine List.pairwise_cons.mpr ⟨?_, h⟩
      intro z hz
      show x ≤ z
      rcases List.mem_cons.mp hz with e | hz
      · omega
      · have h3 : y ≤ z := h'.1 z hz
        omega
    · rename_i hxy
      refine List.pairwise_cons.mpr ⟨?_, ih h'.2⟩
      intro z hz
      show y ≤ z
      rcases List.mem_cons.mp ((insertAsc_perm x ys).mem_iff.mp hz) with e | hz
      · omega
      · exact h'.1 z hz

theorem sortAsc_perm (l : List Int) : (sortAsc l).Perm l := by
  induction l with
  | nil => exact List.Perm.refl _
  | cons x xs ih =>
    simp only [sortAsc]
    exact (insertAsc_perm x _).trans (List.Perm.cons x ih)

theorem sortAsc_sorted (l : List Int) : (sortAsc l).Pairwise (fun x y => x ≤ y) := by
  induction l with
  | nil => simp [sortAsc]
  | cons x xs ih =>
    simp only [sortAsc]
    exact insertAsc_sorted x _ ih

theorem ref_sort_perm (l : List Int) : (ref_sort l).Perm l := by
  unfold ref_sort
  exact List.mergeSort_perm l _

theorem le_trans_dec : ∀ a b c : Int,
    decide (a ≤ b) = true → decide (b ≤ c) = true → decide (a ≤ c) = true := by
  intro a b c h1 h2
  have h3 := of_decide_eq_true h1
  have h4 := of_decide_eq_true h2
  exact decide_eq_true (Int.le_trans h3 h4)

theorem le_total_dec : ∀ a b : Int,
    (decide (a ≤ b) || decide (b ≤ a)) = true := by
  intro a b
  rcases Int.le_total a b with h | h <;> simp [h]

theorem ref_sort_sorted (l : List Int) : (ref_sort l).Pairwise (fun x y => x ≤ y) := by
  have h : (ref_sort l).Pairwise (fun a b => decide (a ≤ b) = true) := by
    unfold ref_sort
    first
      | exact List.pairwise_mergeSort (le := fun a b : Int => decide (a ≤ b)) le_trans_dec le_total_dec l
      | exact List.sorted_mergeSort (le := fun a b : Int => decide (a ≤ b)) le_trans_dec le_total_dec l
  exact h.imp (fun {a b : Int} (h : decide (a ≤ b) = true) => of_decide_eq_true h)

theorem sort_neg (l : List Int) :
    ref_sort (ref_neg l) = ref_neg (ref_rev (ref_sort l)) := by
  apply uniq_sorted
  · exact ref_sort_sorted _
  · unfold ref_neg ref_rev
    rw [List.pairwise_map, List.pairwise_reverse]
    exact (ref_sort_sorted l).imp
      (fun {a b : Int} (h : a ≤ b) => show 0 - b ≤ 0 - a by omega)
  · have h : (ref_neg (ref_rev (ref_sort l))).Perm (ref_neg l) :=
      List.Perm.map (fun x : Int => 0 - x)
        ((List.reverse_perm (ref_sort l)).trans (ref_sort_perm l))
    exact (ref_sort_perm (ref_neg l)).trans h.symm

theorem foldl_sum (l : List Int) : ∀ a : Int, l.foldl (· + ·) a = a + sumAll l := by
  induction l with
  | nil => intro a; simp [sumAll]
  | cons x xs ih =>
    intro a
    simp only [List.foldl_cons, sumAll]
    rw [ih]
    omega

theorem s_inc (l : List Int) : step l '+' = ref_inc l := by
  have e : step l '+' = l.map (fun x => x + 1) := by
    first | (simp [step]; done) | rfl
  rw [e]; rfl

theorem s_dbl (l : List Int) : step l '*' = ref_dbl l := by
  have e : step l '*' = l.map (fun x => x * 2) := by
    first | (simp [step]; done) | rfl
  rw [e]; rfl

theorem s_neg (l : List Int) : step l '-' = ref_neg l := by
  have e : step l '-' = l.map (fun x => -x) := by
    first | (simp [step]; done) | rfl
  rw [e]
  unfold ref_neg
  apply List.map_congr_left
  intro x _
  show -x = 0 - x
  omega

theorem s_sq (l : List Int) : step l '^' = ref_sq l := by
  have e : step l '^' = l.map (fun x => x * x) := by
    first | (simp [step]; done) | rfl
  rw [e]; rfl

theorem s_pos (l : List Int) : step l '>' = ref_pos l := by
  have e : step l '>' = l.filter (fun x => decide (x > 0)) := by
    first | (simp [step]; done) | rfl
  rw [e]; rfl

theorem s_even (l : List Int) : step l '%' = ref_even l := by
  have e : step l '%' = l.filter (fun x => decide (x % 2 = 0)) := by
    first | (simp [step]; done) | rfl
  have f : (fun x : Int => decide (x % 2 = 0)) = (fun x : Int => x % 2 == 0) := by
    funext x
    first
      | rfl
      | (by_cases h : x % 2 = 0 <;> simp [h])
  rw [e, f]; rfl

theorem s_sort (l : List Int) : step l '/' = ref_sort l := by
  have e : step l '/' = sortAsc l := by
    first | (simp [step]; done) | rfl
  rw [e]
  exact uniq_sorted _ _ (sortAsc_sorted l) (ref_sort_sorted l)
    ((sortAsc_perm l).trans (ref_sort_perm l).symm)

theorem s_rev (l : List Int) : step l '~' = ref_rev l := by
  have e : step l '~' = l.reverse := by
    first | (simp [step]; done) | rfl
  rw [e]; rfl

theorem s_tail (l : List Int) : step l '!' = ref_tail l := by
  have e : step l '!' = l.drop 1 := by
    first | (simp [step]; done) | rfl
  rw [e]; rfl

theorem s_sum (l : List Int) : step l '∑' = ref_sum l := by
  have e : step l '∑' = [sumAll l] := by
    first | (simp [step]; done) | rfl
  rw [e]
  unfold ref_sum
  rw [foldl_sum, Int.zero_add]

theorem s_len (l : List Int) : step l '#' = ref_len l := by
  have e : step l '#' = [Int.ofNat l.length] := by
    first | (simp [step]; done) | rfl
  rw [e]; rfl

theorem q1 : ∀ l : List Int, run "^∑" l = refQ1 l := by
  intro l
  rw [run_eq "^∑" ['^', '∑'] (by first | exact String.toList_ofList | simp | rfl | decide)]
  simp only [List.foldl_cons, List.foldl_nil, s_sq, s_sum, refQ1]

theorem q2 : ∀ l : List Int, run "-/" l = refQ2 l := by
  intro l
  rw [run_eq "-/" ['-', '/'] (by first | exact String.toList_ofList | simp | rfl | decide)]
  simp only [List.foldl_cons, List.foldl_nil, s_neg, s_sort, refQ2]

theorem q3 : ∀ l : List Int, run "~!" l = refQ3 l := by
  intro l
  rw [run_eq "~!" ['~', '!'] (by first | exact String.toList_ofList | simp | rfl | decide)]
  simp only [List.foldl_cons, List.foldl_nil, s_rev, s_tail, refQ3]

theorem q4 : ∀ l : List Int, run "%#" l = refQ4 l := by
  intro l
  rw [run_eq "%#" ['%', '#'] (by first | exact String.toList_ofList | simp | rfl | decide)]
  simp only [List.foldl_cons, List.foldl_nil, s_even, s_len, refQ4]

theorem q5 : ∀ l : List Int, run ">^∑" l = refQ5 l := by
  intro l
  rw [run_eq ">^∑" ['>', '^', '∑'] (by first | exact String.toList_ofList | simp | rfl | decide)]
  simp only [List.foldl_cons, List.foldl_nil, s_pos, s_sq, s_sum, refQ5]

theorem q6 : ∀ l : List Int, run "/~!" l = refQ6 l := by
  intro l
  rw [run_eq "/~!" ['/', '~', '!'] (by first | exact String.toList_ofList | simp | rfl | decide)]
  simp only [List.foldl_cons, List.foldl_nil, s_sort, s_rev, s_tail, refQ6]

theorem q7 : ∀ l : List Int, run "->#" l = refQ7 l := by
  intro l
  rw [run_eq "->#" ['-', '>', '#'] (by first | exact String.toList_ofList | simp | rfl | decide)]
  simp only [List.foldl_cons, List.foldl_nil, s_neg, s_pos, s_len, refQ7]

theorem rev_comm (l : List Int) :
    ref_inc (ref_dbl (ref_rev l)) = ref_rev (ref_inc (ref_dbl l)) := by
  simp only [ref_inc, ref_dbl, ref_rev, List.map_reverse]

theorem q8 : ∀ l : List Int, run "~*+" l = refQ8 l := by
  intro l
  rw [run_eq "~*+" ['~', '*', '+'] (by first | exact String.toList_ofList | simp | rfl | decide)]
  simp only [List.foldl_cons, List.foldl_nil, s_rev, s_dbl, s_inc, refQ8]
  exact rev_comm l

theorem q9 : ∀ l : List Int, run "%~*+" l = refQ9 l := by
  intro l
  rw [run_eq "%~*+" ['%', '~', '*', '+'] (by first | exact String.toList_ofList | simp | rfl | decide)]
  simp only [List.foldl_cons, List.foldl_nil, s_even, s_rev, s_dbl, s_inc, refQ9]
  exact rev_comm (ref_even l)

theorem q10 : ∀ l : List Int, run "^+%∑" l = refQ10 l := by
  intro l
  rw [run_eq "^+%∑" ['^', '+', '%', '∑'] (by first | exact String.toList_ofList | simp | rfl | decide)]
  simp only [List.foldl_cons, List.foldl_nil, s_sq, s_inc, s_even, s_sum, refQ10]

theorem sq_tail_neg (m : List Int) :
    ref_sq (ref_tail m) = ref_sq (ref_tail (ref_neg m)) := by
  cases m with
  | nil => rfl
  | cons a t =>
    show List.map (fun x : Int => x * x) t
      = List.map (fun x : Int => x * x) (List.map (fun x : Int => 0 - x) t)
    rw [List.map_map]
    apply List.map_congr_left
    intro x _
    show x * x = (0 - x) * (0 - x)
    rw [Int.zero_sub, Int.neg_mul_neg]

theorem q11 : ∀ l : List Int, run "/~!^" l = refQ11 l := by
  intro l
  rw [run_eq "/~!^" ['/', '~', '!', '^'] (by first | exact String.toList_ofList | simp | rfl | decide)]
  simp only [List.foldl_cons, List.foldl_nil, s_sort, s_rev, s_tail, s_sq, refQ11]
  rw [sort_neg]
  exact sq_tail_neg _

theorem q12 : ∀ l : List Int, run "!>+^∑" l = refQ12 l := by
  intro l
  rw [run_eq "!>+^∑" ['!', '>', '+', '^', '∑'] (by first | exact String.toList_ofList | simp | rfl | decide)]
  simp only [List.foldl_cons, List.foldl_nil, s_tail, s_pos, s_inc, s_sq, s_sum, refQ12]
```