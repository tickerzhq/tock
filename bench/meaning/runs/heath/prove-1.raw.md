```lean
theorem run_of (s : String) (cs : List Char) (h : s.toList = cs) (l : List Int) :
    run s l = runChars cs l := by
  unfold run
  rw [h]

theorem s_inc (l : List Int) : step '+' l = ref_inc l := by
  first | (simp [step, ref_inc]; done) | rfl
theorem s_dbl (l : List Int) : step '*' l = ref_dbl l := by
  first | (simp [step, ref_dbl]; done) | rfl
theorem s_neg (l : List Int) : step '-' l = ref_neg l := by
  simp [step, ref_neg]
theorem s_sq (l : List Int) : step '^' l = ref_sq l := by
  first | (simp [step, ref_sq]; done) | rfl
theorem s_pos (l : List Int) : step '>' l = ref_pos l := by
  first | (simp [step, ref_pos]; done) | rfl
theorem s_even (l : List Int) : step '%' l = ref_even l := by
  have h : step '%' l = l.filter (fun x => decide (x % 2 = 0)) := by
    first | (simp [step]; done) | rfl
  rw [h]
  unfold ref_even
  apply List.filter_congr
  intro x _
  first | rfl | (simp [Bool.eq_iff_iff]; done)
theorem s_rev (l : List Int) : step '~' l = ref_rev l := by
  first | (simp [step, ref_rev]; done) | rfl
theorem s_tail (l : List Int) : step '✂' l = ref_tail l := by
  first | (simp [step, ref_tail]; done) | rfl
theorem s_len (l : List Int) : step '#' l = ref_len l := by
  first | (simp [step, ref_len]; done) | rfl

theorem foldl_eq (l : List Int) : ∀ a : Int, l.foldl (· + ·) a = a + sumAll l := by
  induction l with
  | nil => intro a; simp [sumAll]
  | cons x xs ih =>
    intro a
    simp only [List.foldl_cons, sumAll]
    rw [ih]
    omega

theorem s_sum (l : List Int) : step '∑' l = ref_sum l := by
  have h : step '∑' l = [sumAll l] := by
    first | (simp [step]; done) | rfl
  rw [h]
  unfold ref_sum
  rw [foldl_eq, Int.zero_add]

theorem uniq : ∀ (l1 l2 : List Int), l1.Perm l2 → l1.Pairwise (· ≤ ·) →
    l2.Pairwise (· ≤ ·) → l1 = l2
  | [], [], _, _, _ => rfl
  | [], b :: t2, h, _, _ => by
    have := h.length_eq
    simp at this
  | a :: t1, [], h, _, _ => by
    have := h.length_eq
    simp at this
  | a :: t1, b :: t2, h, h1, h2 => by
    have h1' := List.pairwise_cons.mp h1
    have h2' := List.pairwise_cons.mp h2
    have ha : a ∈ b :: t2 := h.mem_iff.mp (by simp)
    have hb : b ∈ a :: t1 := h.mem_iff.mpr (by simp)
    have hab : a = b := by
      rcases List.mem_cons.mp ha with e | e
      · exact e
      · rcases List.mem_cons.mp hb with f | f
        · exact f.symm
        · have u : a ≤ b := h1'.1 b f
          have v : b ≤ a := h2'.1 a e
          omega
    subst hab
    have hp : t1.Perm t2 := (List.perm_cons a).mp h
    rw [uniq t1 t2 hp h1'.2 h2'.2]

theorem ins_perm (x : Int) (l : List Int) : (insertAsc x l).Perm (x :: l) := by
  induction l with
  | nil => exact List.Perm.refl _
  | cons y ys ih =>
    unfold insertAsc
    split
    · exact List.Perm.refl _
    · exact (ih.cons y).trans (List.Perm.swap x y ys)

theorem ins_sorted (x : Int) (l : List Int) :
    l.Pairwise (· ≤ ·) → (insertAsc x l).Pairwise (· ≤ ·) := by
  induction l with
  | nil => intro _; simp [insertAsc]
  | cons y ys ih =>
    intro h
    have h' := List.pairwise_cons.mp h
    unfold insertAsc
    split
    · rename_i hx
      refine List.pairwise_cons.mpr ⟨?_, h⟩
      intro z hz
      show x ≤ z
      rcases List.mem_cons.mp hz with e | e
      · omega
      · have u : y ≤ z := h'.1 z e
        omega
    · rename_i hx
      refine List.pairwise_cons.mpr ⟨?_, ih h'.2⟩
      intro z hz
      show y ≤ z
      have hz' := (ins_perm x ys).mem_iff.mp hz
      rcases List.mem_cons.mp hz' with e | e
      · omega
      · exact h'.1 z e

theorem sort_perm (l : List Int) : (sortAsc l).Perm l := by
  induction l with
  | nil => exact List.Perm.refl _
  | cons x xs ih =>
    unfold sortAsc
    exact (ins_perm x (sortAsc xs)).trans (ih.cons x)

theorem sort_sorted (l : List Int) : (sortAsc l).Pairwise (· ≤ ·) := by
  induction l with
  | nil => simp [sortAsc]
  | cons x xs ih =>
    unfold sortAsc
    exact ins_sorted x _ ih

theorem ms_sorted (l : List Int) :
    (l.mergeSort (fun a b => decide (a ≤ b))).Pairwise (· ≤ ·) := by
  have tr : ∀ a b c : Int, decide (a ≤ b) = true → decide (b ≤ c) = true →
      decide (a ≤ c) = true := by
    intro a b c h1 h2
    simp only [decide_eq_true_eq] at h1 h2 ⊢
    omega
  have tot : ∀ a b : Int, (decide (a ≤ b) || decide (b ≤ a)) = true := by
    intro a b
    simp only [Bool.or_eq_true, decide_eq_true_eq]
    omega
  have h : (l.mergeSort (fun a b => decide (a ≤ b))).Pairwise
      (fun a b => decide (a ≤ b) = true) := by
    first
      | exact List.pairwise_mergeSort (le := fun a b => decide (a ≤ b)) tr tot l
      | exact List.sorted_mergeSort (le := fun a b => decide (a ≤ b)) tr tot l
  refine h.imp ?_
  intro a b hab
  simpa using hab

theorem sort_eq (l : List Int) : sortAsc l = ref_sort l := by
  unfold ref_sort
  apply uniq
  · exact (sort_perm l).trans (List.mergeSort_perm l _).symm
  · exact sort_sorted l
  · exact ms_sorted l

theorem s_sort (l : List Int) : step '/' l = ref_sort l := by
  have h : step '/' l = sortAsc l := by
    first | (simp [step]; done) | rfl
  rw [h, sort_eq]

theorem rev_comm (l : List Int) :
    ref_inc (ref_dbl (ref_rev l)) = ref_rev (ref_inc (ref_dbl l)) := by
  unfold ref_inc ref_dbl ref_rev
  rw [List.map_reverse, List.map_reverse]

theorem sort_neg (l : List Int) :
    sortAsc (l.map (fun x => 0 - x)) = (sortAsc l).reverse.map (fun x => 0 - x) := by
  apply uniq
  · exact (sort_perm _).trans
      (((List.reverse_perm (sortAsc l)).trans (sort_perm l)).map _).symm
  · exact sort_sorted _
  · rw [List.pairwise_map, List.pairwise_reverse]
    refine (sort_sorted l).imp ?_
    intro a b h
    have h' : a ≤ b := h
    show 0 - b ≤ 0 - a
    omega

theorem sq_tail_neg (X : List Int) :
    ref_sq (ref_tail (X.map (fun x => 0 - x))) = ref_sq (ref_tail X) := by
  cases X with
  | nil => rfl
  | cons a t =>
    show (t.map (fun x : Int => 0 - x)).map (fun x => x * x) = t.map (fun x => x * x)
    rw [List.map_map]
    apply List.map_congr_left
    intro x _
    show (0 - x) * (0 - x) = x * x
    rw [Int.zero_sub, Int.neg_mul_neg]

theorem q11_aux (l : List Int) :
    ref_sq (ref_tail (ref_rev (ref_sort l))) = refQ11 l := by
  show ref_sq (ref_tail ((ref_sort l).reverse))
    = ref_sq (ref_tail (ref_sort (l.map (fun x => 0 - x))))
  rw [← sort_eq, ← sort_eq, sort_neg, sq_tail_neg]

theorem q1 : ∀ l : List Int, run "^∑" l = refQ1 l := by
  intro l
  have h : "^∑".toList = ['^', '∑'] := by
    first | (simp; done) | exact String.toList_ofList | decide +kernel | rfl
  rw [run_of _ _ h]
  simp only [runChars, s_sq, s_sum, refQ1]

theorem q2 : ∀ l : List Int, run "-/" l = refQ2 l := by
  intro l
  have h : "-/".toList = ['-', '/'] := by
    first | (simp; done) | exact String.toList_ofList | decide +kernel | rfl
  rw [run_of _ _ h]
  simp only [runChars, s_neg, s_sort, refQ2]

theorem q3 : ∀ l : List Int, run "~✂" l = refQ3 l := by
  intro l
  have h : "~✂".toList = ['~', '✂'] := by
    first | (simp; done) | exact String.toList_ofList | decide +kernel | rfl
  rw [run_of _ _ h]
  simp only [runChars, s_rev, s_tail, refQ3]

theorem q4 : ∀ l : List Int, run "%#" l = refQ4 l := by
  intro l
  have h : "%#".toList = ['%', '#'] := by
    first | (simp; done) | exact String.toList_ofList | decide +kernel | rfl
  rw [run_of _ _ h]
  simp only [runChars, s_even, s_len, refQ4]

theorem q5 : ∀ l : List Int, run ">^∑" l = refQ5 l := by
  intro l
  have h : ">^∑".toList = ['>', '^', '∑'] := by
    first | (simp; done) | exact String.toList_ofList | decide +kernel | rfl
  rw [run_of _ _ h]
  simp only [runChars, s_pos, s_sq, s_sum, refQ5]

theorem q6 : ∀ l : List Int, run "/~✂" l = refQ6 l := by
  intro l
  have h : "/~✂".toList = ['/', '~', '✂'] := by
    first | (simp; done) | exact String.toList_ofList | decide +kernel | rfl
  rw [run_of _ _ h]
  simp only [runChars, s_sort, s_rev, s_tail, refQ6]

theorem q7 : ∀ l : List Int, run "->#" l = refQ7 l := by
  intro l
  have h : "->#".toList = ['-', '>', '#'] := by
    first | (simp; done) | exact String.toList_ofList | decide +kernel | rfl
  rw [run_of _ _ h]
  simp only [runChars, s_neg, s_pos, s_len, refQ7]

theorem q8 : ∀ l : List Int, run "~*+" l = refQ8 l := by
  intro l
  have h : "~*+".toList = ['~', '*', '+'] := by
    first | (simp; done) | exact String.toList_ofList | decide +kernel | rfl
  rw [run_of _ _ h]
  simp only [runChars, s_rev, s_dbl, s_inc]
  exact rev_comm l

theorem q9 : ∀ l : List Int, run "%~*+" l = refQ9 l := by
  intro l
  have h : "%~*+".toList = ['%', '~', '*', '+'] := by
    first | (simp; done) | exact String.toList_ofList | decide +kernel | rfl
  rw [run_of _ _ h]
  simp only [runChars, s_even, s_rev, s_dbl, s_inc]
  exact rev_comm (ref_even l)

theorem q10 : ∀ l : List Int, run "^+%∑" l = refQ10 l := by
  intro l
  have h : "^+%∑".toList = ['^', '+', '%', '∑'] := by
    first | (simp; done) | exact String.toList_ofList | decide +kernel | rfl
  rw [run_of _ _ h]
  simp only [runChars, s_sq, s_inc, s_even, s_sum, refQ10]

theorem q11 : ∀ l : List Int, run "/~✂^" l = refQ11 l := by
  intro l
  have h : "/~✂^".toList = ['/', '~', '✂', '^'] := by
    first | (simp; done) | exact String.toList_ofList | decide +kernel | rfl
  rw [run_of _ _ h]
  simp only [runChars, s_sort, s_rev, s_tail, s_sq]
  exact q11_aux l

theorem q12 : ∀ l : List Int, run "✂>+^∑" l = refQ12 l := by
  intro l
  have h : "✂>+^∑".toList = ['✂', '>', '+', '^', '∑'] := by
    first | (simp; done) | exact String.toList_ofList | decide +kernel | rfl
  rw [run_of _ _ h]
  simp only [runChars, s_tail, s_pos, s_inc, s_sq, s_sum, refQ12]
```