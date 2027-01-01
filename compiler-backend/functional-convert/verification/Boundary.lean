namespace Nbe.Boundary

inductive Term (α : Type) where
  | lit (value : α)
  | var (name : Nat)
  | run (events : List Nat) (result : Option α)
  | bin (left right : Term α)

abbrev Observation (α : Type) := List Nat × Option α

section Generic

variable {α : Type} (op : α → α → Option α) (env : Nat → α)

def combine (x y : Observation α) : Observation α :=
  match x.2 with
  | none => x
  | some a => (x.1 ++ y.1, y.2.bind (op a))

def eval : Term α → Observation α
  | .lit a => ([], some a)
  | .var name => ([], some (env name))
  | .run events result => (events, result)
  | .bin x y => combine op (eval x) (eval y)

def plain : Term α → Nat → Option Nat
  | .lit _, n | .var _, n => some n
  | .bin x y, n + 1 => (plain x n).bind (plain y)
  | _, _ => none

def fold (ok : α → α → Bool) (guarded : Bool) : Nat → Term α → Term α → Option (Term α)
  | n + 1, .bin x y, z => (fold ok guarded n y z).map (.bin x)
  | n + 1, .lit a, .bin y z =>
    ((if guarded then plain z n else some n).bind (fold ok guarded · (.lit a) y)).map (.bin · z)
  | _, .lit a, .lit b => if ok a b then (op a b).map .lit else none
  | _, _, _ => none
termination_by _ x y => sizeOf x + sizeOf y

theorem combine_silent (x y : Observation α) (hx : x.1 = []) (hy : y.1 = []) :
    (combine op x y).1 = [] := by
  obtain ⟨es, _ | a⟩ := x <;> simp_all [combine]

theorem plain_silent (t : Term α) (n m : Nat) (h : plain t n = some m) : (eval op env t).1 = [] := by
  induction t generalizing n m with
  | lit | var => rfl
  | run => simp [plain] at h
  | bin x y ihx ihy =>
    cases n with
    | zero => simp [plain] at h
    | succ n =>
      obtain ⟨k, hx, hy⟩ := Option.bind_eq_some_iff.mp h
      exact combine_silent op _ _ (ihx n k hx) (ihy k m hy)

variable (assoc : ∀ a b c, (op a b).bind (op · c) = (op b c).bind (op a))
include assoc

theorem combine_assoc (x y z : Observation α) (h : (∀ a b, (op a b).isSome) ∨ z.1 = []) :
    combine op (combine op x y) z = combine op x (combine op y z) := by
  obtain ⟨es, _ | a⟩ := x
  · rfl
  obtain ⟨fs, _ | b⟩ := y
  · rfl
  obtain ⟨gs, _ | c⟩ := z
  · obtain h | rfl := h
    · obtain ⟨v, hv⟩ := Option.isSome_iff_exists.mp (h a b)
      simp [combine, hv]
    · cases hv : op a b <;> simp [combine, hv]
  · have law := assoc a b c
    obtain h | rfl := h
    · obtain ⟨v, hv⟩ := Option.isSome_iff_exists.mp (h a b)
      rw [hv] at law
      simp [combine, hv, ← law]
    · cases hv : op a b <;> rw [hv] at law <;> simp [combine, hv, ← law]

theorem fold_sound (ok : α → α → Bool) (guarded : Bool)
    (total : guarded = false → ∀ a b, (op a b).isSome)
    (n : Nat) (x y result : Term α) (h : fold op ok guarded n x y = some result) :
    eval op env result = eval op env (.bin x y) ∧ (guarded = true → (eval op env y).1 = []) := by
  fun_induction fold op ok guarded n x y generalizing result with
  | case1 n x y z ih =>
    obtain ⟨v, p, rfl⟩ := Option.map_eq_some_iff.mp h
    obtain ⟨sound, silent⟩ := ih v p
    refine ⟨?_, silent⟩
    have regroup : (∀ a b, (op a b).isSome) ∨ (eval op env z).1 = [] := by
      cases guarded <;> simp_all
    simpa only [eval, sound] using (combine_assoc op assoc _ _ _ regroup).symm
  | case2 n a y z ih =>
    obtain ⟨v, q, rfl⟩ := Option.map_eq_some_iff.mp h
    obtain ⟨m, hm, p⟩ := Option.bind_eq_some_iff.mp q
    obtain ⟨sound, silent⟩ := ih m v p
    have quiet : guarded = true → (eval op env z).1 = [] := by
      rintro rfl
      exact plain_silent op env z n m hm
    refine ⟨?_, fun g => combine_silent op _ _ (silent g) (quiet g)⟩
    have regroup : (∀ a b, (op a b).isSome) ∨ (eval op env z).1 = [] := by
      cases guarded <;> simp_all
    simpa only [eval, sound] using combine_assoc op assoc _ _ _ regroup
  | case3 n a b =>
    obtain ⟨v, p, rfl⟩ := Option.map_eq_some_iff.mp h
    exact ⟨by simp [eval, combine, p], fun _ => rfl⟩
  | case4 | case5 => simp at h

end Generic

def append {β : Type} (maximum : Nat) (a b : List β) : Option (List β) :=
  if a.length + b.length ≤ maximum then some (a ++ b) else none

def within {β : Type} (limit : Nat) (a b : List β) : Bool :=
  a.length + b.length ≤ limit

theorem append_assoc {β : Type} (maximum : Nat) (a b c : List β) :
    (append maximum a b).bind (append maximum · c) =
      (append maximum b c).bind (append maximum a) := by
  by_cases left : a.length + b.length ≤ maximum <;>
    by_cases right : b.length + c.length ≤ maximum <;>
    simp [append, left, right, List.length_append, Nat.add_assoc] <;> omega

theorem append_fold_sound {β : Type} (maximum limit : Nat) (env : Nat → List β)
    (n : Nat) (x y result : Term (List β))
    (h : fold (append maximum) (within limit) true n x y = some result) :
    eval (append maximum) env result = eval (append maximum) env (.bin x y) :=
  (fold_sound _ env (append_assoc maximum) _ true (by simp) n x y result h).1

theorem append_fold_literal {β : Type} (maximum limit : Nat) (bounded : limit ≤ maximum)
    (n : Nat) (a b : List β) :
    fold (append maximum) (within limit) true n (.lit a) (.lit b) =
      if a.length + b.length ≤ limit then some (.lit (a ++ b)) else none := by
  unfold fold
  by_cases fits : a.length + b.length ≤ limit
  · have : a.length + b.length ≤ maximum := Nat.le_trans fits bounded
    simp [within, append, fits, this]
  · simp [within, fits]

theorem total_fold_sound {α : Type} (op : α → α → α) (env : Nat → α)
    (assoc : ∀ a b c, op (op a b) c = op a (op b c))
    (n : Nat) (x y result : Term α)
    (h : fold (fun a b => some (op a b)) (fun _ _ => true) false n x y = some result) :
    eval (fun a b => some (op a b)) env result = eval (fun a b => some (op a b)) env (.bin x y) :=
  (fold_sound _ env (by simp [assoc]) _ false (by simp) n x y result h).1

theorem add_fold_sound (env : Nat → BitVec 32) (n : Nat) (x y result : Term (BitVec 32))
    (h : fold (fun a b => some (a + b)) (fun _ _ => true) false n x y = some result) :
    eval (fun a b => some (a + b)) env result = eval (fun a b => some (a + b)) env (.bin x y) :=
  total_fold_sound (· + ·) env BitVec.add_assoc n x y result h

theorem mul_fold_sound (env : Nat → BitVec 32) (n : Nat) (x y result : Term (BitVec 32))
    (h : fold (fun a b => some (a * b)) (fun _ _ => true) false n x y = some result) :
    eval (fun a b => some (a * b)) env result = eval (fun a b => some (a * b)) env (.bin x y) :=
  total_fold_sound (· * ·) env BitVec.mul_assoc n x y result h

theorem move_literal {α : Type} (op : α → α → α)
    (assoc : ∀ a b c, op (op a b) c = op a (op b c)) (comm : ∀ a b, op a b = op b a)
    (env : Nat → α) (x y : Term α) (k : α) :
    let run := eval (fun a b => some (op a b)) env
    run (.bin (.lit k) (.bin x y)) = run (.bin x (.bin (.lit k) y)) ∧
      run (.bin (.bin x y) (.lit k)) = run (.bin (.bin x (.lit k)) y) := by
  dsimp only [eval]
  generalize eval (fun a b => some (op a b)) env x = left
  generalize eval (fun a b => some (op a b)) env y = right
  obtain ⟨es, _ | a⟩ := left <;> obtain ⟨fs, _ | b⟩ := right <;>
    simp [combine, assoc, comm k]

section Search

variable {α : Type} (op : α → α → α)

def search : Nat → Term α → Term α → Nat × Option (Term α)
  | 0, .bin _ _, _ => (0, none)
  | n + 1, .bin prefix_ last, right =>
    match search n last right with
    | (n, some folded) => (n, some (.bin prefix_ folded))
    | (n, none) =>
      match right with
      | .lit k => (search n prefix_ (.lit k)).map id (·.map (.bin · last))
      | _ => (n, none)
  | 0, .lit _, .bin _ _ => (0, none)
  | n + 1, .lit a, .bin first suffix =>
    match search n (.lit a) first with
    | (n, some folded) => (n, some (.bin folded suffix))
    | (n, none) => (search n (.lit a) suffix).map id (·.map (.bin first))
  | n, .lit a, .lit b => (n, some (.lit (op a b)))
  | n, _, _ => (n, none)
termination_by _ x y => sizeOf x + sizeOf y

theorem search_budget (n : Nat) (x y : Term α) : (search op n x y).1 ≤ n := by
  fun_induction search op n x y <;> simp_all <;> omega

theorem search_sound (assoc : ∀ a b c, op (op a b) c = op a (op b c))
    (comm : ∀ a b, op a b = op b a) (env : Nat → α) (n : Nat) (x y result : Term α)
    (h : (search op n x y).2 = some result) :
    eval (fun a b => some (op a b)) env result =
      eval (fun a b => some (op a b)) env (.bin x y) := by
  have regroup := fun u v w =>
    combine_assoc (fun a b => some (op a b)) (by simp [assoc]) u v w (.inl (by simp))
  have move := move_literal op assoc comm env
  fun_induction search op n x y generalizing result <;> simp at h
  case case2 found ih =>
    subst h
    simpa [eval, ih _ (by rw [found])] using (regroup _ _ _).symm
  case case3 ih =>
    obtain ⟨v, p, rfl⟩ := h
    simpa [eval, ih v p] using ((move _ _ _).2).symm
  case case6 found ih =>
    subst h
    simpa [eval, ih _ (by rw [found])] using regroup _ _ _
  case case7 ih =>
    obtain ⟨v, p, rfl⟩ := h
    simpa [eval, ih v p] using ((move _ _ _).1).symm
  case case8 =>
    subst h
    simp [eval, combine]

end Search

theorem add_search_sound (env : Nat → BitVec 32) (n : Nat) (x y result : Term (BitVec 32))
    (h : (search (· + ·) n x y).2 = some result) :
    eval (fun a b => some (a + b)) env result = eval (fun a b => some (a + b)) env (.bin x y) :=
  search_sound (· + ·) BitVec.add_assoc BitVec.add_comm env n x y result h

theorem mul_search_sound (env : Nat → BitVec 32) (n : Nat) (x y result : Term (BitVec 32))
    (h : (search (· * ·) n x y).2 = some result) :
    eval (fun a b => some (a * b)) env result = eval (fun a b => some (a * b)) env (.bin x y) :=
  search_sound (· * ·) BitVec.mul_assoc BitVec.mul_comm env n x y result h

def missed : Term (BitVec 32) := .bin (.bin (.lit 1) (.var 0)) (.bin (.var 1) (.var 2))

theorem miss_spends_budget :
    search (· + ·) 2 missed (.lit 2) = (0, none) ∧
      search (· + ·) 3 missed (.lit 2) =
        (0, some (.bin (.bin (.lit 3) (.var 0)) (.bin (.var 1) (.var 2)))) := by
  simp [missed, search]

def overflow : Term (List Nat) := .bin (.lit [0, 0]) (.lit [1])

def effect : Term (List Nat) := .bin (.lit [2]) (.run [7] (some []))

def regrouped : Term (List Nat) := .bin (.lit [0, 0]) (.bin (.lit [1, 2]) (.run [7] (some [])))

theorem unguarded_regroups (n : Nat) :
    fold (append 2) (within 2) false (n + 2) overflow effect = some regrouped := by
  simp [overflow, effect, regrouped, fold, append, within]

theorem regroup_differs (env : Nat → List Nat) :
    eval (append 2) env (.bin overflow effect) = ([], none) ∧
      eval (append 2) env regrouped = ([7], none) := by
  simp [overflow, regrouped, eval, combine, append]

theorem guarded_rejects (n : Nat) :
    fold (append 2) (within 2) true n overflow effect = none := by
  rcases n with _ | _ | n <;> simp [overflow, effect, fold, plain]

end Nbe.Boundary
