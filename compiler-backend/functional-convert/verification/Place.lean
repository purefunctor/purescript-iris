namespace Nbe

inductive Ty where
  | int
  | bool
  | arr (input output : Ty)
  | pair (left right : Ty)
  | act (result : Ty)
  deriving DecidableEq

abbrev Local := Ty × Nat

structure Operation where
  name : Nat
  method : Bool

inductive Tm : Ty → Type where
  | var {τ} (id : Nat) : Tm τ
  | int (value : Int) : Tm .int
  | bool (value : Bool) : Tm .bool
  | lam {α β} (x : Nat) (body : Tm β) : Tm (.arr α β)
  | app {α β} (function : Tm (.arr α β)) (argument : Tm α) : Tm β
  | letE {α β} (x : Nat) (value : Tm α) (body : Tm β) : Tm β
  | add (left right : Tm .int) : Tm .int
  | pair {α β} (left : Tm α) (right : Tm β) : Tm (.pair α β)
  | ite {τ} (condition : Tm .bool) (yes no : Tm τ) : Tm τ
  | op {α β} (operation : Operation) (argument : Tm α) : Tm β
  | effect {α β} (operation : Operation) (argument : Tm α) : Tm (.act β)
  | bind {α β} (x : Nat) (action : Tm (.act α)) (body : Tm (.act β)) : Tm (.act β)
  | run {τ} (action : Tm (.act τ)) : Tm τ

@[reducible] def Ty.denote (M : Type → Type) : Ty → Type
  | .int => Int
  | .bool => Bool
  | .arr α β => Bool → α.denote M → M (β.denote M)
  | .pair α β => α.denote M × β.denote M
  | .act τ => M (τ.denote M)

abbrev World (M : Type → Type) :=
  Operation → (α β : Ty) → α.denote M → M (β.denote M)

abbrev Env (M : Type → Type) := (x : Local) → x.1.denote M

def Env.set {M} (ρ : Env M) (x : Local) (v : x.1.denote M) : Env M :=
  fun y => if h : x = y then h ▸ v else ρ y

def Tm.method {τ} : Tm τ → Bool
  | .op o _ => o.method
  | _ => false

def eval {M : Type → Type} [Monad M] (w : World M) {τ : Ty} (ρ : Env M) :
    Tm τ → M (τ.denote M)
  | .var id => pure (ρ (τ, id))
  | .int n => pure n
  | .bool b => pure b
  | .lam (α := α) x b => pure fun _ v => eval w (ρ.set (α, x) v) b
  | .app f a => do
    let g ← eval w ρ f
    let v ← eval w ρ a
    g f.method v
  | .letE (α := α) x r b => do
    let v ← eval w ρ r
    eval w (ρ.set (α, x) v) b
  | .add a b => do
    let m ← eval w ρ a
    let n ← eval w ρ b
    pure (m + n : Int)
  | .pair a b => do
    let u ← eval w ρ a
    let v ← eval w ρ b
    pure (u, v)
  | .ite c t e => do
    let b ← eval w ρ c
    if b = true then eval w ρ t else eval w ρ e
  | .op (α := α) o a => do
    let v ← eval w ρ a
    w o α τ v
  | .effect (α := α) (β := β) o a => do
    let v ← eval w ρ a
    pure (w o α β v)
  | .bind (α := α) x a b => do
    let m ← eval w ρ a
    pure do
      let v ← m
      let k ← eval w (ρ.set (α, x) v) b
      k
  | .run a => do
    let m ← eval w ρ a
    m

def Tm.locals {τ : Ty} : Tm τ → List Local
  | .var id => [(τ, id)]
  | .int _ | .bool _ => []
  | .lam _ b => b.locals
  | .app f a => f.locals ++ a.locals
  | .letE _ r b => r.locals ++ b.locals
  | .add a b => a.locals ++ b.locals
  | .pair a b => a.locals ++ b.locals
  | .ite c t e => c.locals ++ (t.locals ++ e.locals)
  | .op _ a => a.locals
  | .effect _ a => a.locals
  | .bind _ a b => a.locals ++ b.locals
  | .run a => a.locals

def Tm.binders {τ : Ty} : Tm τ → List Local
  | .var _ | .int _ | .bool _ => []
  | .lam (α := α) x b => (α, x) :: b.binders
  | .app f a => f.binders ++ a.binders
  | .letE (α := α) x r b => (α, x) :: (r.binders ++ b.binders)
  | .add a b => a.binders ++ b.binders
  | .pair a b => a.binders ++ b.binders
  | .ite c t e => c.binders ++ (t.binders ++ e.binders)
  | .op _ a => a.binders
  | .effect _ a => a.binders
  | .bind (α := α) x a b => (α, x) :: (a.binders ++ b.binders)
  | .run a => a.binders

def Tm.local? {τ : Ty} : Tm τ → Option Local
  | .var id => some (τ, id)
  | _ => none

def subst (x : Local) (r : Tm x.1) {τ : Ty} : Tm τ → Tm τ
  | .var id => if h : x = (τ, id) then (show x.1 = τ from congrArg Prod.fst h) ▸ r else .var id
  | .int n => .int n
  | .bool b => .bool b
  | .lam y b => .lam y (subst x r b)
  | .app f a =>
    if f.local? = some x ∧ r.method = true then .letE x.2 r (.app f a)
    else .app (subst x r f) (subst x r a)
  | .letE y v b => .letE y (subst x r v) (subst x r b)
  | .add a b => .add (subst x r a) (subst x r b)
  | .pair a b => .pair (subst x r a) (subst x r b)
  | .ite c t e => .ite (subst x r c) (subst x r t) (subst x r e)
  | .op o a => .op o (subst x r a)
  | .effect o a => .effect o (subst x r a)
  | .bind y a b => .bind y (subst x r a) (subst x r b)
  | .run a => .run (subst x r a)

def Apart (x : Local) (r : Tm x.1) (binders : List Local) : Prop :=
  ∀ y ∈ binders, y ≠ x ∧ y ∉ r.locals

instance (x r binders) : Decidable (Apart x r binders) :=
  inferInstanceAs (Decidable (∀ y ∈ binders, _))

def stable {τ : Ty} : Tm τ → Bool
  | .var _ | .int _ | .bool _ | .lam _ _ => true
  | .pair a b => stable a && stable b
  | _ => false

def walk (x : Local) {τ : Ty} : Tm τ → Bool
  | .var id => (τ, id) = x
  | .int _ | .bool _ | .lam _ _ => false
  | .app f a => walk x f || stable f && walk x a
  | .letE (α := α) y v b => walk x v || stable v && (α, y) ≠ x && walk x b
  | .add a b => walk x a || stable a && walk x b
  | .pair a b => walk x a || stable a && walk x b
  | .ite c _ _ => walk x c
  | .op _ a => walk x a
  | .effect _ a => walk x a
  | .bind _ a _ => walk x a
  | .run a => walk x a

def place (x : Local) (r : Tm x.1) {τ : Ty} (b : Tm τ) : Tm τ :=
  if Apart x r b.binders ∧ b.locals.count x = 1 ∧ walk x b = true then subst x r b
  else .letE x.2 r b

def quote {τ : Ty} : Tm τ → Tm τ
  | .var id => .var id
  | .int n => .int n
  | .bool b => .bool b
  | .lam x b => .lam x (quote b)
  | .app f a =>
    let g := quote f
    .app (if g.method = f.method then g else f) (quote a)
  | .letE (α := α) x r b => place (α, x) (quote r) (quote b)
  | .add a b => .add (quote a) (quote b)
  | .pair a b => .pair (quote a) (quote b)
  | .ite c t e => .ite (quote c) (quote t) (quote e)
  | .op o a => .op o (quote a)
  | .effect o a => .effect o (quote a)
  | .bind x a b => .bind x (quote a) (quote b)
  | .run a => .run (quote a)

section Environment

variable {M : Type → Type}

theorem Env.set_same (ρ : Env M) (x : Local) (v) : ρ.set x v x = v := by
  simp [Env.set]

theorem Env.set_other (ρ : Env M) {x y : Local} (v) (h : x ≠ y) : ρ.set x v y = ρ y := by
  simp [Env.set, h]

theorem Env.set_comm (ρ : Env M) {x y : Local} (u v) (h : x ≠ y) :
    (ρ.set x u).set y v = (ρ.set y v).set x u := by
  funext z
  by_cases hx : x = z
  · subst hx
    rw [Env.set_other _ _ (Ne.symm h), Env.set_same, Env.set_same]
  · by_cases hy : y = z
    · subst hy
      rw [Env.set_same, Env.set_other _ _ h, Env.set_same]
    · simp [Env.set_other, hx, hy]

theorem Env.set_agree {ρ σ : Env M} {x : Local} {v} {xs : List Local}
    (h : ∀ z ∈ xs, ρ z = σ z) : ∀ z ∈ xs, ρ.set x v z = σ.set x v z := by
  intro z hz
  by_cases hx : x = z
  · subst hx
    rw [Env.set_same, Env.set_same]
  · rw [Env.set_other _ _ hx, Env.set_other _ _ hx, h z hz]

end Environment

section Semantics

variable {M : Type → Type} [Monad M] (w : World M)

theorem eval_agree {τ : Ty} (t : Tm τ) : ∀ {ρ σ : Env M},
    (∀ z ∈ t.locals, ρ z = σ z) → eval w ρ t = eval w σ t := by
  induction t with
  | var id => intro ρ σ h; simp [eval, h _ (List.mem_singleton.2 rfl)]
  | int | bool => intros; rfl
  | lam x b ih =>
    intro ρ σ h
    simp only [eval]
    congr 1
    funext _ v
    exact ih (Env.set_agree h)
  | app f a ihf iha | add f a ihf iha | pair f a ihf iha =>
    intro ρ σ h
    simp only [Tm.locals, List.mem_append] at h
    simp only [eval, ihf fun z hz => h z (.inl hz), iha fun z hz => h z (.inr hz)]
  | letE x r b ihr ihb | bind x r b ihr ihb =>
    intro ρ σ h
    simp only [Tm.locals, List.mem_append] at h
    simp only [eval, ihr fun z hz => h z (.inl hz),
      fun v => ihb (Env.set_agree (x := (_, x)) (v := v) fun z hz => h z (.inr hz))]
  | ite c t e ihc iht ihe =>
    intro ρ σ h
    simp only [Tm.locals, List.mem_append] at h
    simp only [eval, ihc fun z hz => h z (.inl hz), iht fun z hz => h z (.inr (.inl hz)),
      ihe fun z hz => h z (.inr (.inr hz))]
  | op o a ih | effect o a ih | run a ih =>
    intro ρ σ h
    simp only [eval, ih h]

theorem eval_set {τ : Ty} (t : Tm τ) (ρ : Env M) {x : Local} (v) (h : x ∉ t.locals) :
    eval w (ρ.set x v) t = eval w ρ t :=
  eval_agree w t fun _ hz => Env.set_other ρ v fun e => h (e ▸ hz)

end Semantics

theorem walk_locals {τ : Ty} (t : Tm τ) {x : Local} :
    walk x t = true → x ∈ t.locals := by
  induction t with
  | var | int | bool | lam => simp [walk, Tm.locals, eq_comm]
  | app a b iha ihb | add a b iha ihb | pair a b iha ihb | letE _ a b iha ihb =>
    simp only [walk, Bool.or_eq_true, Bool.and_eq_true, Tm.locals, List.mem_append]
    exact fun h => h.imp iha fun h => ihb h.2
  | ite a _ _ ih | bind _ a _ ih => intro h; simp [Tm.locals, ih h]
  | op _ a ih | effect _ a ih | run a ih => exact ih

theorem subst_absent (x : Local) (r : Tm x.1) {τ : Ty} (t : Tm τ) :
    x ∉ t.locals → subst x r t = t := by
  induction t with
  | var id => intro h; simp_all [subst, Tm.locals]
  | app f a ihf iha =>
    intro h
    simp only [Tm.locals, List.mem_append, not_or] at h
    have : f.local? ≠ some x := by
      intro e
      cases f <;> simp_all [Tm.local?, Tm.locals]
    simp [subst, this, ihf h.1, iha h.2]
  | _ => intro h; simp_all [subst, Tm.locals]

theorem subst_method (x : Local) (r : Tm x.1) {τ : Ty} (t : Tm τ)
    (h : ¬(t.local? = some x ∧ r.method = true)) : (subst x r t).method = t.method := by
  cases t with
  | var id =>
    unfold subst
    split
    · next e =>
      obtain ⟨α, x⟩ := x
      cases e
      simpa [Tm.local?, Tm.method] using h
    · rfl
  | app f a =>
    unfold subst
    split <;> rfl
  | _ => rfl

section Placement

variable {M : Type → Type} [Monad M] [LawfulMonad M] (w : World M)

theorem eval_stable {τ : Ty} (t : Tm τ) (ρ : Env M) :
    stable t = true → ∃ v, eval w ρ t = pure v := by
  induction t with
  | var | int | bool | lam => intros; exact ⟨_, rfl⟩
  | pair a b iha ihb =>
    intro h
    have h := Bool.and_eq_true _ _ |>.mp h
    obtain ⟨u, hu⟩ := iha h.1
    obtain ⟨v, hv⟩ := ihb h.2
    exact ⟨_, by simp only [eval, hu, hv, pure_bind]; rfl⟩
  | _ => simp [stable]

abbrev Moves (x : Local) (r : Tm x.1) {τ : Ty} (t : Tm τ) : Prop :=
  ∀ ρ : Env M, t.locals.count x = 1 → walk x t = true → Apart x r t.binders →
    eval w ρ (subst x r t) = eval w ρ r >>= fun v => eval w (ρ.set x v) t

theorem split_count {x : Local} {xs ys : List Local} (h : (xs ++ ys).count x = 1) :
    (x ∈ xs → xs.count x = 1 ∧ x ∉ ys) ∧ (x ∈ ys → ys.count x = 1 ∧ x ∉ xs) := by
  rw [List.count_append] at h
  constructor <;> intro hx <;> have := List.count_pos_iff.2 hx <;>
    exact ⟨by omega, fun hy => by have := List.count_pos_iff.2 hy; omega⟩

theorem move_sequence (x : Local) (r : Tm x.1) {α β : Ty} {γ : Type} (a : Tm α) (b : Tm β)
    (iha : Moves w x r a) (ihb : Moves w x r b) (ρ : Env M)
    (count : (a.locals ++ b.locals).count x = 1)
    (hole : walk x a = true ∨ (stable a = true ∧ walk x b = true))
    (apart : Apart x r (a.binders ++ b.binders))
    (k : α.denote M → β.denote M → M γ) :
    (eval w ρ (subst x r a) >>= fun u => eval w ρ (subst x r b) >>= k u) =
      eval w ρ r >>= fun v => eval w (ρ.set x v) a >>= fun u =>
        eval w (ρ.set x v) b >>= k u := by
  have ha : Apart x r a.binders := fun y hy => apart y (List.mem_append.2 (.inl hy))
  have hb : Apart x r b.binders := fun y hy => apart y (List.mem_append.2 (.inr hy))
  have split := split_count count
  rcases hole with hole | ⟨quiet, hole⟩
  · have here := split.1 (walk_locals a hole)
    simp [iha ρ here.1 hole ha, subst_absent x r b here.2, eval_set w b ρ _ here.2]
  · have here := split.2 (walk_locals b hole)
    obtain ⟨u, hu⟩ := eval_stable w a ρ quiet
    simp [ihb ρ here.1 hole hb, subst_absent x r a here.2, eval_set w a ρ _ here.2, hu]

theorem subst_front (x : Local) (r : Tm x.1) {τ : Ty} (t : Tm τ) : Moves w x r t := by
  induction t with
  | var id =>
    intro ρ _ hole _
    obtain ⟨α, x⟩ := x
    simp only [walk, decide_eq_true_eq] at hole
    cases hole
    simp [subst, eval, Env.set_same]
  | int | bool | lam => intro ρ _ hole; simp [walk] at hole
  | app f a ihf iha =>
    intro ρ count hole apart
    unfold subst
    split
    · rfl
    · next h =>
      simp only [walk, Bool.or_eq_true, Bool.and_eq_true] at hole
      simp only [eval, subst_method x r f h]
      exact move_sequence w x r f a ihf iha ρ count hole apart fun g v => g f.method v
  | add a b iha ihb | pair a b iha ihb =>
    intro ρ count hole apart
    simp only [walk, Bool.or_eq_true, Bool.and_eq_true] at hole
    exact move_sequence w x r a b iha ihb ρ count hole apart _
  | letE y a b iha ihb =>
    intro ρ count hole ha
    simp only [Tm.binders, Apart, List.mem_cons, List.mem_append, forall_eq_or_imp] at ha
    have split := split_count count
    simp only [subst, eval]
    simp only [walk, Bool.or_eq_true, Bool.and_eq_true] at hole
    rcases hole with hole | ⟨⟨quiet, _⟩, hole⟩
    · have here := split.1 (walk_locals a hole)
      simp [iha ρ here.1 hole fun z hz => ha.2 z (.inl hz), subst_absent x r b here.2,
        Env.set_comm _ _ _ (Ne.symm ha.1.1), eval_set w b _ _ here.2]
    · have here := split.2 (walk_locals b hole)
      obtain ⟨u, hu⟩ := eval_stable w a ρ quiet
      simp [subst_absent x r a here.2, eval_set w a ρ _ here.2, hu,
        ihb _ here.1 hole fun z hz => ha.2 z (.inr hz), eval_set w r ρ _ ha.1.2,
        Env.set_comm _ _ _ ha.1.1]
  | ite c t e ihc =>
    intro ρ count hole ha
    simp only [Tm.binders, Apart, List.mem_append] at ha
    have here := (split_count count).1 (walk_locals c hole)
    simp only [List.mem_append, not_or] at here
    simp [subst, eval, ihc ρ here.1 hole fun z hz => ha z (.inl hz),
      subst_absent x r t here.2.1, subst_absent x r e here.2.2,
      eval_set w t ρ _ here.2.1, eval_set w e ρ _ here.2.2]
  | op o a ih | run a ih =>
    intro ρ count hole ha
    simp [subst, eval, ih ρ count hole ha]
  | effect o a ih =>
    intro ρ count hole ha
    simp [subst, eval, ih ρ count hole ha]
  | bind y a b iha =>
    intro ρ count hole ha
    simp only [Tm.binders, Apart, List.mem_cons, List.mem_append, forall_eq_or_imp] at ha
    have here := (split_count count).1 (walk_locals a hole)
    simp [subst, eval, iha ρ here.1 hole fun z hz => ha.2 z (.inl hz),
      subst_absent x r b here.2, Env.set_comm _ _ _ (Ne.symm ha.1.1), eval_set w b _ _ here.2]

theorem place_sound (x : Local) (r : Tm x.1) {τ : Ty} (b : Tm τ) (ρ : Env M) :
    eval w ρ (place x r b) = eval w ρ (.letE x.2 r b) := by
  unfold place
  split
  · next h => simp [subst_front w x r b ρ h.2.1 h.2.2 h.1, eval]
  · rfl

theorem instantiate_sound (x : Local) (r : Tm x.1) {τ : Ty} (b : Tm τ) (ρ : Env M) :
    eval w ρ (place x r b) = eval w ρ (.app (.lam x.2 b) r) := by
  rw [place_sound]
  simp [eval]

theorem apply_let_sound (x : Local) (r : Tm x.1) {α β : Ty} (f : Tm (.arr α β)) (a : Tm α)
    (ρ : Env M) (fresh : x ∉ a.locals) (detached : f.method = false) :
    eval w ρ (.app (.letE x.2 r f) a) = eval w ρ (.letE x.2 r (.app f a)) := by
  simp only [eval, bind_assoc, detached, eval_set w a ρ _ fresh]
  rfl

def lets {τ : Ty} : List ((x : Local) × Tm x.1) → Tm τ → Tm τ
  | [], t => t
  | ⟨x, p⟩ :: ps, t => .letE x.2 p (lets ps t)

theorem split_pair_sound (ps : List ((x : Local) × Tm x.1)) {α β τ : Ty} (l : Tm α) (r : Tm β)
    (a b : Nat) (body : Tm τ) (ρ : Env M) (fresh : (α, a) ∉ r.locals)
    (unused : ∀ p ∈ ps, p.1 ∉ body.locals) :
    (eval w ρ (lets ps (.pair l r)) >>= fun uv =>
      eval w ((ρ.set (α, a) uv.1).set (β, b) uv.2) body) =
      eval w ρ (lets ps (.letE a l (.letE b r body))) := by
  suffices ∀ ρ σ : Env M, (∀ z ∈ body.locals, σ z = ρ z) →
      (eval w ρ (lets ps (.pair l r)) >>= fun uv =>
        eval w ((σ.set (α, a) uv.1).set (β, b) uv.2) body) =
        eval w ρ (lets ps (.letE a l (.letE b r body))) from this ρ ρ fun _ _ => rfl
  induction ps with
  | nil =>
    intro ρ σ h
    simp only [lets, eval, bind_assoc, pure_bind, eval_set w r ρ _ fresh]
    congr 1; funext u; congr 1; funext v
    exact eval_agree w body (Env.set_agree (Env.set_agree h))
  | cons p ps ih =>
    intro ρ σ h
    simp only [lets, eval, bind_assoc]
    congr 1; funext v
    exact ih (fun q hq => unused q (List.mem_cons_of_mem _ hq)) _ _ fun z hz =>
      (h z hz).trans (Env.set_other ρ v fun e => unused p (List.mem_cons_self ..) (e ▸ hz)).symm

theorem quote_sound {τ : Ty} (t : Tm τ) : ∀ ρ : Env M, eval w ρ (quote t) = eval w ρ t := by
  induction t with
  | app f a ihf iha =>
    intro ρ
    simp only [quote, eval, iha]
    split
    · next h => simp only [ihf, h]
    · rfl
  | letE x r b ihr ihb => simp only [quote, place_sound, eval, ihr, ihb, implies_true]
  | _ => intros; simp_all [quote, eval]

end Placement

abbrev Traced := ExceptT Nat (StateM (List (Nat × Bool)))

def observe {τ : Ty} (w : World Traced) (ρ : Env Traced) (t : Tm τ) :=
  ((eval w ρ t).run []).run

theorem quote_observe {τ : Ty} (w : World Traced) (ρ : Env Traced) (t : Tm τ) :
    observe w ρ (quote t) = observe w ρ t := by
  simp only [observe, quote_sound]

namespace Example

abbrev call (n : Nat) (a : Tm .int) : Tm .int := .op ⟨n, false⟩ a
abbrev fail (a : Tm .int) : Tm .int := .op ⟨9, false⟩ a
abbrev method (a : Tm .int) : Tm (.arr .int .int) := .op ⟨8, true⟩ a
abbrev x : Tm .int := .var 0
abbrev y : Tm .int := .var 1
abbrev f : Tm (.arr .int .int) := .var 2
abbrev g : Tm (.arr .int (.arr .int .int)) := .var 3

def default : (τ : Ty) → τ.denote Traced
  | .int => (0 : Int)
  | .bool => true
  | .arr _ β => fun receiver _ => do
    modify (· ++ [(100, receiver)])
    pure (default β)
  | .pair α β => (default α, default β)
  | .act τ => pure (default τ)

def world : World Traced := fun o _ β _ => do
  modify (· ++ [(o.name, false)])
  if o.name = 9 then throw 9 else pure (default β)

def env : Env Traced := fun x => default x.1

def trace {τ : Ty} (t : Tm τ) : List (Nat × Bool) := (observe world env t).2

example : quote (.letE 0 (call 1 (.int 5)) (.letE 1 (call 2 (.int 9)) (.pair x y))) =
    .pair (call 1 (.int 5)) (call 2 (.int 9)) := rfl

example : quote (.letE 0 (call 1 (.int 5)) (.letE 1 (call 2 (.int 9)) (.pair y x))) =
    .letE 0 (call 1 (.int 5)) (.pair (call 2 (.int 9)) x) := rfl

example : quote (.letE 0 (call 1 (.int 5)) (.letE 1 (call 2 x) (.app f y))) =
    .app f (call 2 (call 1 (.int 5))) := rfl

example : quote (.letE 0 (call 1 (.int 5)) (.app (.app g (.int 1)) x)) =
    .letE 0 (call 1 (.int 5)) (.app (.app g (.int 1)) x) := rfl

example : quote (.letE 0 (call 1 (.int 5)) (.app (.app g x) (.int 1))) =
    .app (.app g (call 1 (.int 5))) (.int 1) := rfl

example : quote (.letE 2 (method (.int 5)) (.app f (.int 1))) =
    .letE 2 (method (.int 5)) (.app f (.int 1)) := rfl

example : quote (.app f (.letE 2 (method (.int 5)) (.add (.app f (.int 1)) (.int 3)))) =
    .app f (.add (.letE 2 (method (.int 5)) (.app f (.int 1))) (.int 3)) := rfl

example : quote (.app (.letE 2 (method (.int 5)) f) (.int 1)) =
    .app (.letE 2 (method (.int 5)) f) (.int 1) := rfl

example : quote (.letE 0 (fail (.int 5)) (.lam (α := .int) 1 x)) =
    .letE 0 (fail (.int 5)) (.lam 1 x) := rfl

example : quote (.letE 0 (fail (.int 5)) (.int 1)) =
    .letE 0 (fail (.int 5)) (.int 1) := rfl

example : quote (.letE 0 (.add y (.int 1)) (.pair x (.lam (α := .int) 4 x))) =
    .letE 0 (.add y (.int 1)) (.pair x (.lam 4 x)) := rfl

example : trace (.letE 0 (call 1 y) (.letE 4 (fail x) (.letE 5 (call 2 x) (.int 1)))) ≠
    trace (.letE 0 (call 1 y) (.int 1)) := by decide

example : trace (.letE 0 (call 1 y) (.letE 2 (method x) (.letE 5 (call 2 x) (.app f y)))) ≠
    trace (.letE 0 (call 1 y) (.letE 5 (call 2 x) (.app (method x) y))) := by decide

def differs (x : Local) (r : Tm x.1) {τ : Ty} (b : Tm τ) : Prop :=
  trace (subst x r b) ≠ trace (.letE x.2 r b)

instance (x r) {τ : Ty} (b : Tm τ) : Decidable (differs x r b) :=
  inferInstanceAs (Decidable (_ ≠ _))

example : differs (.int, 0) (call 1 y) (.pair (call 2 y) x) := by decide
example : differs (.int, 0) (call 1 y) (.pair x x) := by decide
example : differs (.int, 0) (call 1 y) (.int 1) := by decide
example : differs (.int, 0) (call 1 y) (.lam (α := .int) 4 x) := by decide
example : differs (.int, 0) (call 1 y) (.ite (.bool false) x y) := by decide
example : differs (.int, 0) (call 1 y) (.app (.app g y) x) := by decide
example : differs (.int, 0) (fail y) (.pair (call 2 y) x) := by decide
example : differs (.int, 0) (call 1 y)
    (.bind (α := .int) (β := .int) 4 (.effect ⟨2, false⟩ y) (.effect ⟨3, false⟩ x)) := by decide

example : trace (.app (method y) y) ≠ trace (.letE 2 (method y) (.app f y)) := by decide

example : trace (.app (.letE 0 (call 1 y) (method x)) y) ≠
    trace (.letE 0 (call 1 y) (.app (method x) y)) := by decide

end Example

end Nbe
