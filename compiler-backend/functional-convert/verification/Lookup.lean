namespace Nbe.Lookup

inductive Describes : List (Option α) → List α → Prop where
  | nil : Describes [] []
  | cons (h : ∀ v, fact = some v → x = v) (tail : Describes facts xs) :
    Describes (fact :: facts) (x :: xs)

def lookup (xs : List α) (i : Int) : Option α :=
  if i < 0 then none else xs[i.toNat]?

def predict (facts : List (Option α)) (i : Int) : Option (Option α) :=
  if i < 0 then some none else
    match facts[i.toNat]? with
    | none => some none
    | some fact => fact.map some

theorem read_slot {facts : List (Option α)} {xs : List α} (h : Describes facts xs) (n : Nat) :
    ∀ result, (match facts[n]? with
      | none => some none
      | some fact => fact.map some) = some result → xs[n]? = result := by
  induction h generalizing n with
  | nil => simp
  | @cons fact x facts xs h _ ih =>
    cases n with
    | zero =>
      cases fact with
      | none => simp
      | some v => simp [h v rfl]
    | succ n => simpa using ih n

theorem predict_sound {facts : List (Option α)} {xs : List α} (h : Describes facts xs)
    (i : Int) {result : Option α} (p : predict facts i = some result) : lookup xs i = result := by
  by_cases hi : i < 0
  · simpa [lookup, predict, hi] using p
  · simp only [lookup, predict, hi, ↓reduceIte] at *
    exact read_slot h _ _ p

theorem strict_lookup {facts : List (Option α)} (build : List ε × Option (List α))
    (h : ∀ xs, build.2 = some xs → Describes facts xs)
    (i : Int) {result : Option α} (p : predict facts i = some result) :
    (build.1, build.2.map (fun xs => lookup xs i)) = (build.1, build.2.map (fun _ => result)) := by
  cases e : build.2 with
  | none => rfl
  | some xs => simp [predict_sound (h xs e) i p]

example : predict [some 1, none, some 3] 1 = none := rfl
example : predict [some 1, none, some 3] 3 = some none := rfl
example : predict [some 1, none, some 3] (-1) = some none := rfl

end Nbe.Lookup
