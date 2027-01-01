namespace Nbe.Boundary

inductive Term (α : Type) where
  | lit (value : α)
  | run (events : List Nat) (result : Option α)
  | bin (left right : Term α)

variable {α : Type} (op : α → α → α)

abbrev Observation (α : Type) := List Nat × Option α

def combine (x y : Observation α) : Observation α :=
  match x.2 with
  | none => x
  | some a => (x.1 ++ y.1, y.2.map (op a))

def eval : Term α → Observation α
  | .lit a => ([], some a)
  | .run events result => (events, result)
  | .bin x y => combine op (eval x) (eval y)

def fold : Nat → Term α → Term α → Option (Term α)
  | _, .lit a, .lit b => some (.lit (op a b))
  | n + 1, .bin x y, z => (fold n y z).map (.bin x)
  | n + 1, .lit a, .bin y z => (fold n (.lit a) y).map (.bin · z)
  | _, _, _ => none

variable (assoc : ∀ a b c, op (op a b) c = op a (op b c))
include assoc

theorem combine_assoc (x y z : Observation α) :
    combine op (combine op x y) z = combine op x (combine op y z) := by
  obtain ⟨es, _ | a⟩ := x
  · rfl
  obtain ⟨fs, _ | b⟩ := y
  · rfl
  obtain ⟨gs, _ | c⟩ := z <;> simp [combine, List.append_assoc, assoc]

theorem fold_sound (n : Nat) (x y result : Term α) (h : fold op n x y = some result) :
    eval op result = eval op (.bin x y) := by
  induction n generalizing x y result with
  | zero => cases x <;> cases y <;> simp [fold] at h; subst result; rfl
  | succ n ih =>
    cases x with
    | run => cases y <;> simp [fold] at h
    | bin a b =>
      obtain ⟨c, p, rfl⟩ := Option.map_eq_some_iff.mp h
      simpa only [eval, ih b y c p] using
        (combine_assoc op assoc (eval op a) (eval op b) (eval op y)).symm
    | lit a =>
      cases y with
      | run => simp [fold] at h
      | lit => simp [fold] at h; subst result; rfl
      | bin b c =>
        obtain ⟨v, p, rfl⟩ := Option.map_eq_some_iff.mp h
        simpa only [eval, ih (.lit a) b v p] using
          combine_assoc op assoc (eval op (.lit a)) (eval op b) (eval op c)

end Nbe.Boundary
