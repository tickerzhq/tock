All 12 statements are true as written, and the block below has a proof for each one. I had no tools here, so I haven't compiled it. Where a core lemma name or the way string literals reduce could differ by version, I added `first | ... | ...` fallbacks.

```lean
theorem aux_insertAsc_perm (x : Int) (l : List Int) :
    (insertAsc x l).Perm (x :: l) := by
  induction l with
  | nil => exact List.Perm.refl _
  | cons y ys ih =>
    simp only [insertAsc]
    split
    · exact List.Perm.refl _
    · exact (List.Perm.cons y ih).trans (List.Perm.swap x y ys)

theorem aux_insertAsc_sorted (x : Int) (l : List Int) :
    l.Pairwise (fun a b : Int => a ≤ b) →
    (insertAsc x l).Pairwise (fun a b : Int => a ≤ b) := by
  induction l with
  | nil => intro _; simp [insertAsc]
  | cons y ys ih =>
    intro h
    have h' := List.pairwise_cons.1 h
    simp only [insertAsc]
    split
    · rename_i hxy
      refine List.pairwise_cons.2 ⟨?_, h⟩
      intro z hz
      show x ≤ z
      rcases List.mem_cons.1 hz with e | e
      · rw [e]; exact hxy
      · exact Int.le_trans hxy (h'.1 z e)
    · rename_i hxy
      refine List.pairwise_cons.2 ⟨?_, ih h'.2⟩
      intro z hz
      show y ≤ z
      have hz' := (aux_insertAsc_perm x ys).mem_iff.1 hz
      rcases List.mem_cons.1 hz' with e | e
      · omega
      · exact h'.1 z e

theorem aux_sortAsc_perm (l : List Int) : (sortAsc l).Perm l := by
  induction l with
  | nil => exact List.Perm.refl _
  | cons x xs ih =>
    exact (aux_insertAsc_perm x (sortAsc xs)).trans (List.Perm.cons x ih)

theorem aux_sortAsc_sorted (l : List Int) :
    (sortAsc l).Pairwise (fun a b : Int => a ≤ b) := by
  induction l with
  | nil => exact List.Pairwise.nil
  | cons x xs ih => exact aux_insertAsc_sorted x (sortAsc xs) ih

theorem aux_uniq : ∀ (l1 l2 : List Int), l1.Perm l2 →
    l1.Pairwise (fun a b : Int => a ≤ b) →
    l2.Pairwise (fun a b : Int => a ≤ b) → l1 = l2 := by
  intro l1
  induction l1 with
  | nil =>
    intro l2 p _ _
    have hl := p.length_eq
    cases l2 with
    | nil => rfl
    | cons b l2 => simp at hl
  | cons a l1 ih =>
    intro l2 p s1 s2
    cases l2 with
    | nil =>
      have hl := p.length_eq
      simp at hl
    | cons b l2 =>
      have hab : a = b := by
        have ha : a ∈ b :: l2 := p.mem_iff.1 (by simp)
        have hb : b ∈ a :: l1 := p.mem_iff.2 (by simp)
        rcases List.mem_cons.1 ha with h | h
        · exact h
        · rcases List.mem_cons.1 hb with h' | h'
          · exact h'.symm
          · exact Int.le_antisymm ((List.pairwise_cons.1 s1).1 b h')
              ((List.pairwise_cons.1 s2).1 a h)
      subst hab
      have p' : l1.Perm l2 := by
        first
          | exact List.Perm.cons_inv p
          | exact (List.perm_cons a).1 p
      rw [ih l2 p' (List.pairwise_cons.1 s1).2 (List.pairwise_cons.1 s2).2]

theorem aux_ref_sort_perm (l : List Int) : (ref_sort l).Perm l := by
  unfold ref_sort
  exact List.mergeSort_perm l _

theorem aux_ref_sort_sorted (l : List Int) :
    (ref_sort l).Pairwise (fun a b : Int => a ≤ b) := by
  have ht : ∀ a b c : Int, decide (a ≤ b) = true → decide (b ≤ c) = true →
      decide (a ≤ c) = true := by
    intro a b c h1 h2
    exact decide_eq_true (Int.le_trans (of_decide_eq_true h1) (of_decide_eq_true h2))
  have htot : ∀ a b : Int, (decide (a ≤ b) || decide (b ≤ a)) = true := by
    intro a b
    rcases Int.le_total a b with h | h
    · simp [h]
    · simp [h]
  have h : (l.mergeSort (fun a b => decide (a ≤ b))).Pairwise
      (fun a b : Int => decide (a ≤ b) = true) := by
    first
      | exact List.pairwise_mergeSort ht htot l
      | exact List.sorted_mergeSort ht htot l
  unfold ref_sort
  exact List.Pairwise.imp (fun h => of_decide_eq_true h) h

theorem aux_foldl_total (l : List Int) :
    ∀ a : Int, l.foldl (· + ·) a = a + total l := by
  induction l with
  | nil => intro a; simp [total]
  | cons x xs ih =>
    intro a
    simp only [List.foldl_cons, total]
    rw [ih, Int.add_assoc]

theorem st_inc (l : List Int) : step '+' l = ref_inc l := by
  have h : step '+' l = l.map (fun x => x + 1) := by
    first | simp [step] | rfl
  exact h

theorem st_dbl (l : List Int) : step '*' l = ref_dbl l := by
  have h : step '*' l = l.map (fun x => x * 2) := by
    first | simp [step] | rfl
  exact h

theorem st_neg (l : List Int) : step '~' l = ref_neg l := by
  have h : step '~' l = l.map (fun x => -x) := by
    first | simp [step] | rfl
  rw [h]
  unfold ref_neg
  apply List.map_congr_left
  intro x _
  show -x = 0 - x
  omega

theorem st_sq (l : List Int) : step '^' l = ref_sq l := by
  have h : step '^' l = l.map (fun x => x * x) := by
    first | simp [step] | rfl
  exact h

theorem st_pos (l : List Int) : step '>' l = ref_pos l := by
  have h : step '>' l = l.filter (fun x => decide (0 < x)) := by
    first | simp [step] | rfl
  exact h

theorem st_even (l : List Int) : step '%' l = ref_even l := by
  have h : step '%' l = l.filter (fun x => decide (x % 2 = 0)) := by
    first | simp [step] | rfl
  have e : (fun x : Int => decide (x % 2 = 0)) = (fun x : Int => x % 2 == 0) := by
    funext x
    first
      | rfl
      | (rw [Bool.eq_iff_iff]; simp)
  rw [h, e]
  rfl

theorem st_sort (l : List Int) : step '/' l = ref_sort l := by
  have h : step '/' l = sortAsc l := by
    first | simp [step] | rfl
  rw [h]
  exact aux_uniq _ _ ((aux_sortAsc_perm l).trans (aux_ref_sort_perm l).symm)
    (aux_sortAsc_sorted l) (aux_ref_sort_sorted l)

theorem st_rev (l : List Int) : step '@' l = ref_rev l := by
  have h : step '@' l = l.reverse := by
    first | simp [step] | rfl
  exact h

theorem st_tail (l : List Int) : step '!' l = ref_tail l := by
  have h : step '!' l = dropFirst l := by
    first | simp [step] | rfl
  rw [h]
  cases l <;> rfl

theorem st_sum (l : List Int) : step '$' l = ref_sum l := by
  have h : step '$' l = [total l] := by
    first | simp [step] | rfl
  rw [h]
  unfold ref_sum
  rw [aux_foldl_total, Int.zero_add]

theorem st_len (l : List Int) : step '#' l = ref_len l := by
  have h : step '#' l = [Int.ofNat l.length] := by
    first | simp [step] | rfl
  exact h

theorem aux_rev_maps (l : List Int) :
    ref_inc (ref_dbl (ref_rev l)) = ref_rev (ref_inc (ref_dbl l)) := by
  simp only [ref_inc, ref_dbl, ref_rev, List.map_reverse]

theorem aux_sort_neg (l : List Int) :
    ref_sort (ref_neg l) = ref_neg (ref_rev (ref_sort l)) := by
  have hs : (ref_neg (ref_rev (ref_sort l))).Pairwise (fun a b : Int => a ≤ b) := by
    unfold ref_neg ref_rev
    rw [List.pairwise_map, List.pairwise_reverse]
    exact List.Pairwise.imp (fun {a b} h => by
      show 0 - b ≤ 0 - a
      have h' : a ≤ b := h
      omega) (aux_ref_sort_sorted l)
  have hp : (ref_neg (ref_rev (ref_sort l))).Perm (ref_neg l) := by
    unfold ref_neg ref_rev
    exact List.Perm.map _ ((List.reverse_perm _).trans (aux_ref_sort_perm l))
  exact aux_uniq _ _ ((aux_ref_sort_perm (ref_neg l)).trans hp.symm)
    (aux_ref_sort_sorted _) hs

theorem aux_sq_tail_neg (m : List Int) :
    ref_sq (ref_tail (ref_neg m)) = ref_sq (ref_tail m) := by
  cases m with
  | nil => rfl
  | cons x xs =>
    show (xs.map (fun x : Int => 0 - x)).map (fun x : Int => x * x)
      = xs.map (fun x : Int => x * x)
    rw [List.map_map]
    apply List.map_congr_left
    intro y _
    show (0 - y) * (0 - y) = y * y
    rw [Int.zero_sub, Int.neg_mul_neg]

theorem str1 : "^$".toList = ['^', '$'] := by
  first | apply String.toList_ofList | simp | decide | rfl | decide +kernel
theorem str2 : "~/".toList = ['~', '/'] := by
  first | apply String.toList_ofList | simp | decide | rfl | decide +kernel
theorem str3 : "@!".toList = ['@', '!'] := by
  first | apply String.toList_ofList | simp | decide | rfl | decide +kernel
theorem str4 : "%#".toList = ['%', '#'] := by
  first | apply String.toList_ofList | simp | decide | rfl | decide +kernel
theorem str5 : ">^$".toList = ['>', '^', '$'] := by
  first | apply String.toList_ofList | simp | decide | rfl | decide +kernel
theorem str6 : "/@!".toList = ['/', '@', '!'] := by
  first | apply String.toList_ofList | simp | decide | rfl | decide +kernel
theorem str7 : "~>#".toList = ['~', '>', '#'] := by
  first | apply String.toList_ofList | simp | decide | rfl | decide +kernel
theorem str8 : "@*+".toList = ['@', '*', '+'] := by
  first | apply String.toList_ofList | simp | decide | rfl | decide +kernel
theorem str9 : "%@*+".toList = ['%', '@', '*', '+'] := by
  first | apply String.toList_ofList | simp | decide | rfl | decide +kernel
theorem str10 : "^+%$".toList = ['^', '+', '%', '$'] := by
  first | apply String.toList_ofList | simp | decide | rfl | decide +kernel
theorem str11 : "/@!^".toList = ['/', '@', '!', '^'] := by
  first | apply String.toList_ofList | simp | decide | rfl | decide +kernel
theorem str12 : "!>+^$".toList = ['!', '>', '+', '^', '$'] := by
  first | apply String.toList_ofList | simp | decide | rfl | decide +kernel

theorem q1 : ∀ l : List Int, run "^$" l = refQ1 l := by
  intro l
  unfold run
  rw [str1]
  show step '$' (step '^' l) = ref_sum (ref_sq l)
  rw [st_sum, st_sq]

theorem q2 : ∀ l : List Int, run "~/" l = refQ2 l := by
  intro l
  unfold run
  rw [str2]
  show step '/' (step '~' l) = ref_sort (ref_neg l)
  rw [st_sort, st_neg]

theorem q3 : ∀ l : List Int, run "@!" l = refQ3 l := by
  intro l
  unfold run
  rw [str3]
  show step '!' (step '@' l) = ref_tail (ref_rev l)
  rw [st_tail, st_rev]

theorem q4 : ∀ l : List Int, run "%#" l = refQ4 l := by
  intro l
  unfold run
  rw [str4]
  show step '#' (step '%' l) = ref_len (ref_even l)
  rw [st_len, st_even]

theorem q5 : ∀ l : List Int, run ">^$" l = refQ5 l := by
  intro l
  unfold run
  rw [str5]
  show step '$' (step '^' (step '>' l)) = ref_sum (ref_sq (ref_pos l))
  rw [st_sum, st_sq, st_pos]

theorem q6 : ∀ l : List Int, run "/@!" l = refQ6 l := by
  intro l
  unfold run
  rw [str6]
  show step '!' (step '@' (step '/' l)) = ref_tail (ref_rev (ref_sort l))
  rw [st_tail, st_rev, st_sort]

theorem q7 : ∀ l : List Int, run "~>#" l = refQ7 l := by
  intro l
  unfold run
  rw [str7]
  show step '#' (step '>' (step '~' l)) = ref_len (ref_pos (ref_neg l))
  rw [st_len, st_pos, st_neg]

theorem q8 : ∀ l : List Int, run "@*+" l = refQ8 l := by
  intro l
  unfold run
  rw [str8]
  show step '+' (step '*' (step '@' l)) = ref_rev (ref_inc (ref_dbl l))
  rw [st_inc, st_dbl, st_rev, aux_rev_maps]

theorem q9 : ∀ l : List Int, run "%@*+" l = refQ9 l := by
  intro l
  unfold run
  rw [str9]
  show step '+' (step '*' (step '@' (step '%' l)))
    = ref_rev (ref_inc (ref_dbl (ref_even l)))
  rw [st_inc, st_dbl, st_rev, st_even, aux_rev_maps]

theorem q10 : ∀ l : List Int, run "^+%$" l = refQ10 l := by
  intro l
  unfold run
  rw [str10]
  show step '$' (step '%' (step '+' (step '^' l)))
    = ref_sum (ref_even (ref_inc (ref_sq l)))
  rw [st_sum, st_even, st_inc, st_sq]

theorem q11 : ∀ l : List Int, run "/@!^" l = refQ11 l := by
  intro l
  unfold run
  rw [str11]
  show step '^' (step '!' (step '@' (step '/' l)))
    = ref_sq (ref_tail (ref_sort (ref_neg l)))
  rw [st_sq, st_tail, st_rev, st_sort, aux_sort_neg, aux_sq_tail_neg]

theorem q12 : ∀ l : List Int, run "!>+^$" l = refQ12 l := by
  intro l
  unfold run
  rw [str12]
  show step '$' (step '^' (step '+' (step '>' (step '!' l))))
    = ref_sum (ref_sq (ref_inc (ref_pos (ref_tail l))))
  rw [st_sum, st_sq, st_inc, st_pos, st_tail]
```