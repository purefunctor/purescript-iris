namespace Nbe

inductive Lit where
  | int (value : Int)
  | number (bits : Nat)
  | string (value : String)
  | char (value : Char)
  | boolean (value : Bool)
  deriving DecidableEq

structure Ctor where
  owner : Nat
  name : Nat
  deriving DecidableEq

inductive Value where
  | neutral (n : Nat)
  | lit (l : Lit)
  | con (c : Ctor) (args : List Value)
  | arr (items : List Value)
  | record (fields : List (Nat × Value))

inductive Pat where
  | wild
  | var (x : Nat)
  | named (x : Nat) (p : Pat)
  | lit (l : Lit)
  | con (c : Ctor) (args : List Pat)
  | arr (items : List Pat)
  | record (fields : List (Nat × Pat))

abbrev Bindings := List (Nat × Value)

mutual
def Value.subst (ρ : Nat → Value) : Value → Value
  | .neutral n => ρ n
  | .lit l => .lit l
  | .con c args => .con c (substList ρ args)
  | .arr items => .arr (substList ρ items)
  | .record fields => .record (substFields ρ fields)
def substList (ρ : Nat → Value) : List Value → List Value
  | [] => []
  | v :: vs => v.subst ρ :: substList ρ vs
def substFields (ρ : Nat → Value) : List (Nat × Value) → List (Nat × Value)
  | [] => []
  | (f, v) :: fs => (f, v.subst ρ) :: substFields ρ fs
end

def lookup (f : Nat) : List (Nat × Value) → Option Value
  | [] => none
  | (g, v) :: rest =>
    match lookup f rest with
    | some w => some w
    | none => if g = f then some v else none

def Lit.test (numEq : Nat → Nat → Bool) : Lit → Lit → Bool
  | .number a, .number b => numEq a b
  | a, b => a == b

mutual
def matchPat (numEq : Nat → Nat → Bool) : Pat → Value → Option Bindings
  | .wild, _ => some []
  | .var x, v => some [(x, v)]
  | .named x p, v => (matchPat numEq p v).map ((x, v) :: ·)
  | .lit e, .lit a => if Lit.test numEq e a then some [] else none
  | .con c ps, .con c' vs => if c.name = c'.name then matchList numEq ps vs else none
  | .arr ps, .arr vs => if ps.length = vs.length then matchList numEq ps vs else none
  | .record fs, .record items => matchFields numEq fs items
  | _, _ => none
def matchList (numEq : Nat → Nat → Bool) : List Pat → List Value → Option Bindings
  | [], [] => some []
  | p :: ps, v :: vs =>
    (matchPat numEq p v).bind fun σ => (matchList numEq ps vs).map (σ ++ ·)
  | _, _ => none
def matchFields (numEq : Nat → Nat → Bool) : List (Nat × Pat) → List (Nat × Value) → Option Bindings
  | [], _ => some []
  | (f, p) :: fs, items =>
    (lookup f items).bind fun v =>
      (matchPat numEq p v).bind fun σ => (matchFields numEq fs items).map (σ ++ ·)
end

structure Arm (β : Type) where
  patterns : List Pat
  body : β

def evalCase (numEq : Nat → Nat → Bool) (vs : List Value) : List (Arm β) → Option (Bindings × β)
  | [] => none
  | arm :: rest =>
    match matchList numEq arm.patterns vs with
    | some σ => some (σ, arm.body)
    | none => evalCase numEq vs rest

inductive Decision where
  | yes (σ : Bindings)
  | no
  | unknown

def Decision.bind : Decision → (Bindings → Decision) → Decision
  | .yes σ, k => k σ
  | .no, _ => .no
  | .unknown, _ => .unknown

def Decision.map (f : Bindings → Bindings) : Decision → Decision
  | .yes σ => .yes (f σ)
  | .no => .no
  | .unknown => .unknown

def Lit.known : Lit → Lit → Decision
  | .int a, .int b => if a = b then .yes [] else .no
  | .string a, .string b => if a = b then .yes [] else .no
  | .char a, .char b => if a = b then .yes [] else .no
  | .boolean a, .boolean b => if a = b then .yes [] else .no
  | _, _ => .unknown

mutual
def decidePat : Pat → Value → Decision
  | .wild, _ => .yes []
  | .var x, v => .yes [(x, v)]
  | .named x p, v => (decidePat p v).map ((x, v) :: ·)
  | .lit e, .lit a => Lit.known e a
  | .con c ps, .con c' vs =>
    if c = c' then decidePats ps vs
    else if c.name = c'.name then .unknown
    else .no
  | .arr ps, .arr vs => if ps.length = vs.length then decidePats ps vs else .no
  | .record fs, .record items => decideFields fs items
  | _, _ => .unknown
def decidePats : List Pat → List Value → Decision
  | [], [] => .yes []
  | p :: ps, v :: vs => (decidePat p v).bind fun σ => (decidePats ps vs).map (σ ++ ·)
  | _, _ => .unknown
def decideFields : List (Nat × Pat) → List (Nat × Value) → Decision
  | [], _ => .yes []
  | (f, p) :: fs, items =>
    match lookup f items with
    | none => .unknown
    | some v => (decidePat p v).bind fun σ => (decideFields fs items).map (σ ++ ·)
end

structure Scrutinee where
  stable : Bool
  value : Value

inductive Column where
  | known (σ : Bindings)
  | test (p : Pat)

def Column.ignored : Column → Bool
  | .known _ => true
  | .test .wild => true
  | .test _ => false

def Column.bindings : Column → Bindings
  | .known σ => σ
  | .test _ => []

def bindings (cs : List Column) : Bindings :=
  cs.flatMap Column.bindings

def specializeColumns : List Pat → List Scrutinee → Option (List Column)
  | [], [] => some []
  | p :: ps, s :: ss =>
    match (if s.stable then decidePat p s.value else .unknown) with
    | .no => none
    | .yes σ => (specializeColumns ps ss).map (.known σ :: ·)
    | .unknown => (specializeColumns ps ss).map (.test p :: ·)
  | _, _ => none

def specialize (ss : List Scrutinee) : List (Arm β) → List (List Column × β)
  | [] => []
  | arm :: rest =>
    match specializeColumns arm.patterns ss with
    | none => specialize ss rest
    | some cs =>
      if cs.all Column.ignored then [(cs, arm.body)] else (cs, arm.body) :: specialize ss rest

inductive Selection (β : Type) where
  | hit (σ : Bindings) (body : β)
  | residual (arms : List (List Column × β))

def select (ss : List Scrutinee) (arms : List (Arm β)) : Selection β :=
  match specialize ss arms with
  | (cs, body) :: rest =>
    if cs.all Column.ignored && ss.all (·.stable) then .hit (bindings cs) body
    else .residual ((cs, body) :: rest)
  | [] => .residual []

def matchColumns (numEq : Nat → Nat → Bool) (ρ : Nat → Value) :
    List Column → List Value → Option Bindings
  | [], [] => some []
  | .known σ :: cs, _ :: vs => (matchColumns numEq ρ cs vs).map (substFields ρ σ ++ ·)
  | .test p :: cs, v :: vs =>
    (matchPat numEq p v).bind fun σ => (matchColumns numEq ρ cs vs).map (σ ++ ·)
  | _, _ => none

def evalResidual (numEq : Nat → Nat → Bool) (ρ : Nat → Value) (vs : List Value) :
    List (List Column × β) → Option (Bindings × β)
  | [] => none
  | (cs, body) :: rest =>
    match matchColumns numEq ρ cs vs with
    | some σ => some (σ, body)
    | none => evalResidual numEq ρ vs rest

def Selection.eval (numEq : Nat → Nat → Bool) (ρ : Nat → Value) (vs : List Value) :
    Selection β → Option (Bindings × β)
  | .hit σ body => some (substFields ρ σ, body)
  | .residual arms => evalResidual numEq ρ vs arms

def close (ρ : Nat → Value) (ss : List Scrutinee) : List Value :=
  ss.map (·.value.subst ρ)

def Decision.Sound (ρ : Nat → Value) : Decision → Option Bindings → Prop
  | .yes σ, r => r = some (substFields ρ σ)
  | .no, r => r = none
  | .unknown, _ => True

theorem substFields_append (ρ : Nat → Value) (a b : Bindings) :
    substFields ρ (a ++ b) = substFields ρ a ++ substFields ρ b := by
  induction a with
  | nil => simp [substFields]
  | cons x a ih => cases x; simp [substFields, ih]

theorem substList_length (ρ : Nat → Value) (vs : List Value) :
    (substList ρ vs).length = vs.length := by
  induction vs with
  | nil => simp [substList]
  | cons v vs ih => simp [substList, ih]

theorem lookup_subst (ρ : Nat → Value) (f : Nat) (items : List (Nat × Value)) :
    lookup f (substFields ρ items) = (lookup f items).map (·.subst ρ) := by
  induction items with
  | nil => simp [lookup, substFields]
  | cons x items ih =>
    cases x with
    | mk g v =>
      simp only [substFields, lookup, ih]
      cases lookup f items <;> by_cases h : g = f <;> simp [h]

theorem Decision.Sound.map {ρ : Nat → Value} {d : Decision} {r : Option Bindings}
    {f g : Bindings → Bindings} (h : d.Sound ρ r)
    (hf : ∀ σ, substFields ρ (f σ) = g (substFields ρ σ)) : (d.map f).Sound ρ (r.map g) := by
  cases d <;> simp_all [Decision.Sound, Decision.map]

theorem Decision.Sound.bind {ρ : Nat → Value} {d : Decision} {r : Option Bindings}
    {k : Bindings → Decision} {k' : Bindings → Option Bindings} (h : d.Sound ρ r)
    (hk : ∀ σ, (k σ).Sound ρ (k' (substFields ρ σ))) : (d.bind k).Sound ρ (r.bind k') := by
  cases d <;> simp_all [Decision.Sound, Decision.bind]

theorem Lit.known_sound (numEq : Nat → Nat → Bool) (ρ : Nat → Value) (e a : Lit) :
    (Lit.known e a).Sound ρ (if Lit.test numEq e a then some [] else none) := by
  cases e <;> cases a <;> simp only [Lit.known, Lit.test] <;>
    first
      | exact True.intro
      | (rename_i a b; by_cases h : a = b <;> simp [h, Decision.Sound, substFields])

mutual
theorem decidePat_sound (numEq : Nat → Nat → Bool) (ρ : Nat → Value) :
    (p : Pat) → (v : Value) → (decidePat p v).Sound ρ (matchPat numEq p (v.subst ρ))
  | .wild, v => by simp [decidePat, matchPat, Decision.Sound, substFields]
  | .var x, v => by simp [decidePat, matchPat, Decision.Sound, substFields]
  | .named x p, v => by
    simp only [decidePat, matchPat]
    exact (decidePat_sound numEq ρ p v).map (by simp [substFields])
  | .lit e, v => by
    cases v <;> simp only [decidePat, Decision.Sound]
    simp only [matchPat, Value.subst]
    exact Lit.known_sound numEq ρ e _
  | .con c ps, v => by
    cases v <;> simp only [decidePat, Decision.Sound]
    rename_i c' vs
    simp only [matchPat, Value.subst]
    by_cases h : c = c'
    · simp only [h, ite_true]
      exact decidePats_sound numEq ρ ps vs
    · by_cases n : c.name = c'.name <;> simp [h, n]
  | .arr ps, v => by
    cases v <;> simp only [decidePat, Decision.Sound]
    rename_i vs
    simp only [matchPat, Value.subst, substList_length]
    by_cases h : ps.length = vs.length
    · simp only [h, ite_true]
      exact decidePats_sound numEq ρ ps vs
    · simp [h]
  | .record fs, v => by
    cases v <;> simp only [decidePat, Decision.Sound]
    simp only [matchPat, Value.subst]
    exact decideFields_sound numEq ρ fs _
theorem decidePats_sound (numEq : Nat → Nat → Bool) (ρ : Nat → Value) :
    (ps : List Pat) → (vs : List Value) →
      (decidePats ps vs).Sound ρ (matchList numEq ps (substList ρ vs))
  | [], [] => by simp [decidePats, matchList, substList, Decision.Sound, substFields]
  | [], _ :: _ => by simp [decidePats, Decision.Sound]
  | _ :: _, [] => by simp [decidePats, Decision.Sound]
  | p :: ps, v :: vs => by
    simp only [decidePats, matchList, substList]
    exact (decidePat_sound numEq ρ p v).bind fun σ =>
      (decidePats_sound numEq ρ ps vs).map (substFields_append ρ σ)
theorem decideFields_sound (numEq : Nat → Nat → Bool) (ρ : Nat → Value) :
    (fs : List (Nat × Pat)) → (items : List (Nat × Value)) →
      (decideFields fs items).Sound ρ (matchFields numEq fs (substFields ρ items))
  | [], items => by simp [decideFields, matchFields, Decision.Sound, substFields]
  | (f, p) :: fs, items => by
    simp only [decideFields, matchFields, lookup_subst]
    cases lookup f items with
    | none => simp [Decision.Sound]
    | some v =>
      simp only [Option.map_some, Option.bind_some]
      exact (decidePat_sound numEq ρ p v).bind fun σ =>
        (decideFields_sound numEq ρ fs items).map (substFields_append ρ σ)
end

theorem specializeColumns_sound (numEq : Nat → Nat → Bool) (ρ : Nat → Value) :
    (ps : List Pat) → (ss : List Scrutinee) →
      (specializeColumns ps ss).bind (matchColumns numEq ρ · (close ρ ss)) =
        matchList numEq ps (close ρ ss)
  | [], [] => by simp [specializeColumns, matchColumns, matchList, close]
  | [], _ :: _ => by simp [specializeColumns, matchList, close]
  | _ :: _, [] => by simp [specializeColumns, matchList, close]
  | p :: ps, s :: ss => by
    have ih := specializeColumns_sound numEq ρ ps ss
    have hd : (if s.stable then decidePat p s.value else .unknown).Sound ρ
        (matchPat numEq p (s.value.subst ρ)) := by
      cases s.stable
      · exact True.intro
      · exact decidePat_sound numEq ρ p s.value
    simp only [close, List.map_cons] at ih ⊢
    simp only [specializeColumns, matchList]
    generalize (if s.stable then decidePat p s.value else Decision.unknown) = d at hd
    cases d with
    | no => simp [Decision.Sound] at hd; simp [hd]
    | yes σ =>
      simp only [Decision.Sound] at hd
      rw [hd, ← ih]
      cases specializeColumns ps ss <;> simp [matchColumns]
    | unknown =>
      rw [← ih]
      cases specializeColumns ps ss <;> simp [matchColumns]

theorem specializeColumns_length :
    (ps : List Pat) → (ss : List Scrutinee) → (cs : List Column) →
      specializeColumns ps ss = some cs → cs.length = ss.length
  | [], [], cs, h => by simp [specializeColumns] at h; simp [← h]
  | [], _ :: _, cs, h => by simp [specializeColumns] at h
  | _ :: _, [], cs, h => by simp [specializeColumns] at h
  | p :: ps, s :: ss, cs, h => by
    simp only [specializeColumns] at h
    split at h
    · simp at h
    all_goals
      cases r : specializeColumns ps ss with
      | none => simp [r] at h
      | some rest =>
        simp [r] at h
        simp [← h, specializeColumns_length ps ss rest r]

theorem matchColumns_ignored (numEq : Nat → Nat → Bool) (ρ : Nat → Value) :
    (cs : List Column) → (vs : List Value) → cs.length = vs.length →
      cs.all Column.ignored = true →
      matchColumns numEq ρ cs vs = some (substFields ρ (bindings cs))
  | [], [], _, _ => by simp [matchColumns, bindings, substFields]
  | [], _ :: _, h, _ => by simp at h
  | _ :: _, [], h, _ => by simp at h
  | c :: cs, v :: vs, h, a => by
    simp only [List.all_cons, Bool.and_eq_true] at a
    have ih := matchColumns_ignored numEq ρ cs vs (by simpa using h) a.2
    cases c with
    | known σ =>
      simp [matchColumns, ih, bindings, Column.bindings, substFields_append]
    | test p =>
      cases p <;> simp [Column.ignored] at a
      simp [matchColumns, matchPat, ih, bindings, Column.bindings]

theorem specialize_length (ss : List Scrutinee) :
    (arms : List (Arm β)) → ∀ entry ∈ specialize ss arms, entry.1.length = ss.length
  | [], entry, h => by simp [specialize] at h
  | arm :: rest, entry, h => by
    have ih := specialize_length ss rest entry
    simp only [specialize] at h
    cases r : specializeColumns arm.patterns ss with
    | none => simp only [r] at h; exact ih h
    | some cs =>
      have n := specializeColumns_length arm.patterns ss cs r
      simp only [r] at h
      split at h
      · simp at h; simp [h, n]
      · simp at h
        cases h with
        | inl e => simp [e, n]
        | inr m => exact ih m

theorem specialize_sound (numEq : Nat → Nat → Bool) (ρ : Nat → Value) (ss : List Scrutinee) :
    (arms : List (Arm β)) →
      evalResidual numEq ρ (close ρ ss) (specialize ss arms) = evalCase numEq (close ρ ss) arms
  | [] => by simp [specialize, evalResidual, evalCase]
  | arm :: rest => by
    have ih := specialize_sound numEq ρ ss rest
    have hc := specializeColumns_sound numEq ρ arm.patterns ss
    simp only [specialize, evalCase]
    cases r : specializeColumns arm.patterns ss with
    | none =>
      simp only [r, Option.bind_none] at hc
      simp [← hc, ih]
    | some cs =>
      simp only [r, Option.bind_some] at hc
      have n := specializeColumns_length arm.patterns ss cs r
      simp only [← hc]
      split
      · rename_i a
        simp [evalResidual, matchColumns_ignored numEq ρ cs (close ρ ss) (by simp [close, n]) a]
      · simp only [evalResidual, ih]

theorem select_sound (numEq : Nat → Nat → Bool) (ρ : Nat → Value) (ss : List Scrutinee)
    (arms : List (Arm β)) :
    (select ss arms).eval numEq ρ (close ρ ss) = evalCase numEq (close ρ ss) arms := by
  rw [← specialize_sound numEq ρ ss arms]
  have n := specialize_length ss arms
  simp only [select]
  cases e : specialize ss arms with
  | nil => rfl
  | cons entry rest =>
    cases entry with
    | mk cs body =>
      have m := n (cs, body) (by simp [e])
      simp only
      split
      · rename_i a
        simp only [Bool.and_eq_true] at a
        simp [Selection.eval, evalResidual,
          matchColumns_ignored numEq ρ cs (close ρ ss) (by simp [close, m]) a.1]
      · rfl

theorem select_hit_stable (ss : List Scrutinee) (arms : List (Arm β)) (σ : Bindings) (body : β)
    (h : select ss arms = .hit σ body) : ss.all (·.stable) = true := by
  simp only [select] at h
  split at h
  · split at h
    · rename_i a
      simp only [Bool.and_eq_true] at a
      exact a.2
    · cases h
  · cases h

theorem specializeColumns_keep (p : Pat) (ps : List Pat) (s : Scrutinee) (ss : List Scrutinee)
    (h : s.stable = false ∨ decidePat p s.value = .unknown) :
    specializeColumns (p :: ps) (s :: ss) = (specializeColumns ps ss).map (.test p :: ·) := by
  cases h with
  | inl u => simp [specializeColumns, u]
  | inr u => cases s.stable <;> simp [specializeColumns, u]

theorem specializeColumns_drop (p : Pat) (ps : List Pat) (s : Scrutinee) (ss : List Scrutinee)
    (t : s.stable = true) (h : decidePat p s.value = .no) :
    specializeColumns (p :: ps) (s :: ss) = none := by
  simp [specializeColumns, t, h]

def tuple : Ctor := ⟨0, 0⟩
def nothing : Ctor := ⟨1, 1⟩
def just : Ctor := ⟨2, 2⟩
def foreignJust : Ctor := ⟨3, 2⟩
def one : Lit := .int 1
def two : Lit := .int 2

example : decidePat (.con just [.var 7]) (.con just [.neutral 0]) = .yes [(7, .neutral 0)] := rfl

example : decidePat (.con nothing []) (.con just [.neutral 0]) = .no := rfl

example : decidePat (.con just [.wild]) (.con foreignJust [.neutral 0]) = .unknown := rfl

example : decidePat (.lit (.number 0)) (.lit (.number 0)) = .unknown := rfl

example :
    decidePat (.con tuple [.con nothing [], .lit one]) (.con tuple [.neutral 0, .lit two]) =
      .unknown := rfl

example :
    decidePat (.con tuple [.lit one, .con nothing []]) (.con tuple [.lit two, .neutral 0]) =
      .no := rfl

example :
    specializeColumns [.named 7 (.con just [.lit one]), .var 8]
        [⟨true, .con just [.neutral 0]⟩, ⟨true, .neutral 1⟩] =
      some [.test (.named 7 (.con just [.lit one])), .known [(8, .neutral 1)]] := rfl

example :
    specializeColumns [.var 7] [⟨false, .con just [.neutral 0]⟩] = some [.test (.var 7)] := rfl

example :
    select [⟨true, .con just [.neutral 0]⟩]
        [⟨[.con nothing []], 0⟩, ⟨[.con just [.var 7]], 1⟩, ⟨[.wild], 2⟩] =
      .hit [(7, .neutral 0)] 1 := rfl

example :
    select [⟨true, .neutral 0⟩, ⟨true, .lit one⟩]
        [⟨[.con nothing [], .lit two], 0⟩, ⟨[.con just [.var 7], .lit one], 1⟩,
          ⟨[.wild, .var 8], 2⟩, ⟨[.wild, .wild], 3⟩] =
      .residual
        [([.test (.con just [.var 7]), .known []], 1), ([.known [], .known [(8, .lit one)]], 2)] :=
  rfl

inductive Outcome (β : Type) where
  | fail
  | miss
  | hit (σ : Bindings) (body : β)

abbrev Run (ε β : Type) := List ε × Outcome β

abbrev Alternatives (γ β : Type) := List (γ × β)

def step (r : List ε × Option Bool) (σ : Bindings) (body : β) (k : Run ε β) : Run ε β :=
  match r with
  | (es, none) => (es, .fail)
  | (es, some true) => (es, .hit σ body)
  | (es, some false) => (es ++ k.1, k.2)

def andGuard (left right : List ε × Option Bool) : List ε × Option Bool :=
  match left with
  | (es, some true) => (es ++ right.1, right.2)
  | other => other

def runGuards (σ : Bindings) (body : β) (k : Run ε β) : List (List ε × Option Bool) → Run ε β
  | [] => ([], .hit σ body)
  | (es, some true) :: rest =>
    let next := runGuards σ body k rest
    (es ++ next.1, next.2)
  | r :: _ => step r σ body k

theorem andGuards_sound (σ : Bindings) (body : β) (k : Run ε β)
    (tests : List (List ε × Option Bool)) :
    step (tests.foldl andGuard ([], some true)) σ body k = runGuards σ body k tests := by
  suffices ∀ r, step (tests.foldl andGuard r) σ body k = runGuards σ body k (r :: tests) by
    simpa [runGuards] using this ([], some true)
  induction tests with
  | nil =>
    rintro ⟨es, _ | (_ | _)⟩ <;> simp [step, runGuards]
  | cons test rest ih =>
    rintro ⟨es, _ | (_ | _)⟩ <;> rw [List.foldl_cons, ih] <;>
      rcases test with ⟨events, _ | (_ | _)⟩ <;> simp [andGuard, runGuards, step]

def evalAlternatives (ev : Bindings → γ → List ε × Option Bool) (σ : Bindings) :
    Alternatives γ β → Run ε β → Run ε β
  | [], k => k
  | (g, body) :: rest, k => step (ev σ g) σ body (evalAlternatives ev σ rest k)

def evalGuarded (ev : Bindings → γ → List ε × Option Bool) (numEq : Nat → Nat → Bool)
    (vs : List Value) : List (Arm (Alternatives γ β)) → Run ε β
  | [] => ([], .miss)
  | arm :: rest =>
    match matchList numEq arm.patterns vs with
    | some σ => evalAlternatives ev σ arm.body (evalGuarded ev numEq vs rest)
    | none => evalGuarded ev numEq vs rest

def withRest : List (Arm β) → List (Arm (β × List (Arm β)))
  | [] => []
  | arm :: rest => ⟨arm.patterns, (arm.body, rest)⟩ :: withRest rest

inductive Tree (γ β : Type) where
  | commit (σ : Bindings) (body : β)
  | branch (σ : Bindings) (guard : γ) (body : β) (otherwise : Tree γ β)
  | continue (arms : List (Arm (Alternatives γ β)))

def Tree.eval (ev : Bindings → γ → List ε × Option Bool) (numEq : Nat → Nat → Bool)
    (ρ : Nat → Value) (vs : List Value) : Tree γ β → Run ε β
  | .commit σ body => ([], .hit (substFields ρ σ) body)
  | .branch σ g body otherwise =>
    step (ev (substFields ρ σ) g) (substFields ρ σ) body (otherwise.eval ev numEq ρ vs)
  | .continue arms => evalGuarded ev numEq vs arms

def chain (static : Bindings → γ → Option Bool) (σ : Bindings) :
    Alternatives γ β → Option (Tree γ β) → Option (Tree γ β)
  | [], fallthrough => fallthrough
  | (g, body) :: rest, fallthrough =>
    match static σ g with
    | some true => some (.commit σ body)
    | some false => chain static σ rest fallthrough
    | none => (chain static σ rest fallthrough).map (.branch σ g body)

def planGuards (static : Bindings → γ → Option Bool) (ss : List Scrutinee)
    (arms : List (Arm (Alternatives γ β))) : Option (Tree γ β) :=
  match select ss (withRest arms) with
  | .hit σ (alternatives, rest) => chain static σ alternatives (some (.continue rest))
  | .residual _ => none

def StaticSound (ev : Bindings → γ → List ε × Option Bool) (static : Bindings → γ → Option Bool)
    (ρ : Nat → Value) :=
  ∀ σ g b, static σ g = some b → ev (substFields ρ σ) g = ([], some b)

theorem evalGuarded_case (ev : Bindings → γ → List ε × Option Bool) (numEq : Nat → Nat → Bool)
    (vs : List Value) :
    (arms : List (Arm (Alternatives γ β))) →
      evalGuarded ev numEq vs arms =
        match evalCase numEq vs (withRest arms) with
        | none => ([], .miss)
        | some (σ, alternatives, rest) =>
          evalAlternatives ev σ alternatives (evalGuarded ev numEq vs rest)
  | [] => rfl
  | arm :: rest => by
    have ih := evalGuarded_case ev numEq vs rest
    simp only [evalGuarded, withRest, evalCase]
    cases matchList numEq arm.patterns vs with
    | none => exact ih
    | some σ => rfl

theorem chain_sound {ev : Bindings → γ → List ε × Option Bool}
    {static : Bindings → γ → Option Bool} {ρ : Nat → Value} (numEq : Nat → Nat → Bool)
    (vs : List Value) (σ : Bindings) (hs : StaticSound ev static ρ)
    {fallthrough : Option (Tree γ β)} {k : Run ε β}
    (hf : ∀ t, fallthrough = some t → t.eval ev numEq ρ vs = k) :
    (alternatives : Alternatives γ β) → (tree : Tree γ β) →
      chain static σ alternatives fallthrough = some tree →
      tree.eval ev numEq ρ vs = evalAlternatives ev (substFields ρ σ) alternatives k
  | [], tree, h => hf tree h
  | (g, body) :: rest, tree, h => by
    have ih := chain_sound numEq vs σ hs hf rest
    simp only [chain] at h
    simp only [evalAlternatives]
    cases s : static σ g with
    | none =>
      simp only [s] at h
      cases c : chain static σ rest fallthrough with
      | none => simp [c] at h
      | some otherwise =>
        simp [c] at h
        simp [← h, Tree.eval, ih otherwise c]
    | some b =>
      simp only [s] at h
      rw [hs σ g b s]
      cases b with
      | true => simp at h; simp [← h, Tree.eval, step]
      | false => simp at h; simp [step, ih tree h]

theorem guard_hit_sound {ev : Bindings → γ → List ε × Option Bool}
    {static : Bindings → γ → Option Bool} (numEq : Nat → Nat → Bool) (ρ : Nat → Value)
    (ss : List Scrutinee) (arms rest : List (Arm (Alternatives γ β))) (σ : Bindings)
    (alternatives : Alternatives γ β) (fallthrough : Option (Tree γ β)) (tree : Tree γ β)
    (hit : select ss (withRest arms) = .hit σ (alternatives, rest))
    (hs : StaticSound ev static ρ)
    (hf : ∀ t, fallthrough = some t →
      t.eval ev numEq ρ (close ρ ss) = evalGuarded ev numEq (close ρ ss) rest)
    (h : chain static σ alternatives fallthrough = some tree) :
    ss.all (·.stable) = true ∧
      tree.eval ev numEq ρ (close ρ ss) = evalGuarded ev numEq (close ρ ss) arms := by
  refine ⟨select_hit_stable ss (withRest arms) σ (alternatives, rest) hit, ?_⟩
  have s := select_sound numEq ρ ss (withRest arms)
  rw [hit] at s
  simp only [Selection.eval] at s
  rw [evalGuarded_case ev numEq (close ρ ss) arms, ← s]
  exact chain_sound numEq (close ρ ss) σ hs hf alternatives tree h

theorem planGuards_sound {ev : Bindings → γ → List ε × Option Bool}
    {static : Bindings → γ → Option Bool} (numEq : Nat → Nat → Bool) (ρ : Nat → Value)
    (ss : List Scrutinee) (arms : List (Arm (Alternatives γ β))) (tree : Tree γ β)
    (hs : StaticSound ev static ρ) (h : planGuards static ss arms = some tree) :
    ss.all (·.stable) = true ∧
      tree.eval ev numEq ρ (close ρ ss) = evalGuarded ev numEq (close ρ ss) arms := by
  simp only [planGuards] at h
  cases e : select ss (withRest arms) with
  | residual _ => simp [e] at h
  | hit σ entry =>
    cases entry with
    | mk alternatives rest =>
      simp only [e] at h
      exact guard_hit_sound numEq ρ ss arms rest σ alternatives _ tree e hs
        (fun t r => by cases r; rfl) h

theorem chain_total (static : Bindings → γ → Option Bool) (σ : Bindings) :
    (alternatives : Alternatives γ β) →
      ((chain static σ alternatives none).isSome = true ↔
        ∃ entry ∈ alternatives, static σ entry.1 = some true)
  | [] => by simp [chain]
  | (g, body) :: rest => by
    have ih := chain_total static σ rest
    simp only [chain]
    cases s : static σ g with
    | none => simp [s, ih]
    | some b => cases b <;> simp [s, ih]

def parity (_ : Bindings) (g : Nat) : List Nat × Option Bool :=
  ([g], if g = 9 then none else some (g % 2 = 0))

def literal (_ : Bindings) (g : Nat) : Option Bool :=
  if g = 100 then some true else if g = 101 then some false else none

def silent (σ : Bindings) (g : Nat) : List Nat × Option Bool :=
  if g = 100 then ([], some true) else if g = 101 then ([], some false) else parity σ g

def scrutinee : List Scrutinee := [⟨true, .con just [.neutral 0]⟩]

def guarded (alternatives : Alternatives Nat Nat) : List (Arm (Alternatives Nat Nat)) :=
  [⟨[.con nothing []], [(100, 0)]⟩, ⟨[.con just [.var 7]], alternatives⟩, ⟨[.wild], [(100, 9)]⟩]

example :
    planGuards literal scrutinee (guarded [(1, 1), (3, 2)]) =
      some (.branch [(7, .neutral 0)] 1 1 (.branch [(7, .neutral 0)] 3 2
        (.continue [⟨[.wild], [(100, 9)]⟩]))) := rfl

example :
    (evalGuarded silent (fun a b => a == b) (close .neutral scrutinee)
      (guarded [(1, 1), (3, 2)])).1 = [1, 3] := rfl

example :
    (evalGuarded silent (fun a b => a == b) (close .neutral scrutinee)
      (guarded [(1, 1), (2, 2), (3, 3)])).1 = [1, 2] := rfl

example :
    (evalGuarded silent (fun a b => a == b) (close .neutral scrutinee)
      (guarded [(1, 1), (9, 2), (2, 3)])).1 = [1, 9] := rfl

example :
    chain literal [(7, .neutral 0)] [(1, 1), (101, 2), (100, 3), (2, 4)] none =
      some (Tree.branch [(7, .neutral 0)] 1 1 (.commit [(7, .neutral 0)] 3)) := rfl

example : chain literal [] [(1, 1), (101, 2)] (none : Option (Tree Nat Nat)) = none := rfl

example :
    planGuards literal [⟨false, .con just [.neutral 0]⟩] (guarded [(1, 1)]) = none := rfl

example :
    planGuards literal [⟨true, .con just [.neutral 0]⟩]
      (⟨[.con foreignJust [.wild]], [(2, 0)]⟩ :: guarded [(1, 1)]) = none := rfl

end Nbe
