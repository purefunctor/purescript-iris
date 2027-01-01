namespace Nbe.Kernel

inductive Ty where
  | bool
  | product (left right : Ty)
  | arrow (domain range : Ty)

def Denote : Ty → Type
  | .bool => Bool
  | .product a b => Denote a × Denote b
  | .arrow a b => Denote a → Denote b

abbrev Context := List Ty

inductive Var : Context → Ty → Type where
  | here : Var (a :: Γ) a
  | there : Var Γ a → Var (b :: Γ) a

abbrev Env (Γ : Context) (F : Ty → Type) := ∀ {a}, Var Γ a → F a

def extend {F : Ty → Type} (ρ : Env Γ F) (x : F a) : Env (a :: Γ) F
  | _, .here => x
  | _, .there i => ρ i

inductive Term : Context → Ty → Type where
  | var : Var Γ a → Term Γ a
  | lit : Bool → Term Γ .bool
  | pair : Term Γ a → Term Γ b → Term Γ (.product a b)
  | fst : Term Γ (.product a b) → Term Γ a
  | snd : Term Γ (.product a b) → Term Γ b
  | lam : Term (a :: Γ) b → Term Γ (.arrow a b)
  | app : Term Γ (.arrow a b) → Term Γ a → Term Γ b
  | bind : Term Γ a → Term (a :: Γ) b → Term Γ b
  | branch : Term Γ .bool → Term Γ a → Term Γ a → Term Γ a

def run (ρ : Env Γ Denote) : Term Γ a → Denote a
  | .var i => ρ i
  | .lit b => b
  | .pair x y => (run ρ x, run ρ y)
  | .fst t => (run ρ t).1
  | .snd t => (run ρ t).2
  | .lam body => fun x => run (extend ρ x) body
  | .app f x => run ρ f (run ρ x)
  | .bind x body => run (extend ρ (run ρ x)) body
  | .branch c t f => bif run ρ c then run ρ t else run ρ f

abbrev Ren (Γ Δ : Context) := Env Γ (Var Δ)

def under (r : Ren Γ Δ) : Ren (a :: Γ) (a :: Δ) := extend (fun i => .there (r i)) .here

def rename (r : Ren Γ Δ) : Term Γ a → Term Δ a
  | .var i => .var (r i)
  | .lit b => .lit b
  | .pair x y => .pair (rename r x) (rename r y)
  | .fst t => .fst (rename r t)
  | .snd t => .snd (rename r t)
  | .lam body => .lam (rename (under r) body)
  | .app f x => .app (rename r f) (rename r x)
  | .bind x body => .bind (rename r x) (rename (under r) body)
  | .branch c t f => .branch (rename r c) (rename r t) (rename r f)

def Value (Γ : Context) : Ty → Type
  | .bool => Term Γ .bool ⊕ Bool
  | .product a b => Term Γ (.product a b) ⊕ (Value Γ a × Value Γ b)
  | .arrow a b => Term Γ (.arrow a b) ⊕ (∀ {Δ}, Ren Γ Δ → Value Δ a → Value Δ b)

def reflect {a} (t : Term Γ a) : Value Γ a := by cases a <;> exact .inl t

def weaken (r : Ren Γ Δ) : (a : Ty) → Value Γ a → Value Δ a
  | .bool, .inl t => .inl (rename r t)
  | .bool, .inr b => .inr b
  | .product _ _, .inl t => .inl (rename r t)
  | .product a b, .inr (x, y) => .inr (weaken r a x, weaken r b y)
  | .arrow _ _, .inl t => .inl (rename r t)
  | .arrow _ _, .inr f => .inr fun s => f (fun i => s (r i))

def reify : (a : Ty) → Value Γ a → Term Γ a
  | .bool, .inl t => t
  | .bool, .inr b => .lit b
  | .product _ _, .inl t => t
  | .product a b, .inr (x, y) => .pair (reify a x) (reify b y)
  | .arrow _ _, .inl t => t
  | .arrow _ b, .inr f => .lam (reify b (f Var.there (reflect (.var .here))))

def evaluate (σ : Env Γ (Value Δ)) : Term Γ a → Value Δ a
  | .var i => σ i
  | .lit b => .inr b
  | .pair x y => .inr (evaluate σ x, evaluate σ y)
  | .fst t => match evaluate σ t with
    | .inl u => reflect (.fst u)
    | .inr p => p.1
  | .snd t => match evaluate σ t with
    | .inl u => reflect (.snd u)
    | .inr p => p.2
  | .lam body => .inr fun r x => evaluate (extend (fun i => weaken r _ (σ i)) x) body
  | .app f x => match evaluate σ f with
    | .inl u => reflect (.app u (reify _ (evaluate σ x)))
    | .inr k => k (fun i => i) (evaluate σ x)
  | .bind x body => evaluate (extend σ (evaluate σ x)) body
  | .branch c t f => match evaluate σ c with
    | .inl u => reflect (.branch u (reify _ (evaluate σ t)) (reify _ (evaluate σ f)))
    | .inr b => bif b then evaluate σ t else evaluate σ f

def normalize (t : Term Γ a) : Term Γ a := reify a (evaluate (fun i => reflect (.var i)) t)

def Extends (ρ : Env Γ Denote) (δ : Env Δ Denote) (r : Ren Γ Δ) :=
  ∀ {a} (i : Var Γ a), δ (r i) = ρ i

theorem Extends.under {ρ : Env Γ Denote} {δ : Env Δ Denote} {r : Ren Γ Δ}
    (h : Extends ρ δ r) (x : Denote a) : Extends (extend ρ x) (extend δ x) (Kernel.under r) := by
  intro _ i
  cases i with
  | here => rfl
  | there i => exact h i

theorem rename_sound (t : Term Γ a) {ρ : Env Γ Denote} {δ : Env Δ Denote} {r : Ren Γ Δ}
    (h : Extends ρ δ r) : run δ (rename r t) = run ρ t := by
  induction t generalizing Δ with
  | var i => exact h i
  | lit => rfl
  | pair _ _ x y | app _ _ x y => simp only [rename, run, x h, y h] <;> rfl
  | fst _ x | snd _ x => simp only [rename, run, x h]
  | lam _ body => funext x; exact body (h.under x)
  | bind _ _ x body => simp only [rename, run, x h]; exact body (h.under _)
  | branch _ _ _ c t f => simp only [rename, run, c h, t h, f h]

def Represents (ρ : Env Γ Denote) : (a : Ty) → Value Γ a → Denote a → Prop
  | .bool, .inl t, x => run ρ t = x
  | .bool, .inr b, x => b = x
  | .product _ _, .inl t, x => run ρ t = x
  | .product a b, .inr (u,v), x => Represents ρ a u x.1 ∧ Represents ρ b v x.2
  | .arrow _ _, .inl t, x => run ρ t = x
  | .arrow a b, .inr k, f => ∀ {Δ} (δ : Env Δ Denote) (r : Ren Γ Δ), Extends ρ δ r →
      ∀ v x, Represents δ a v x → Represents δ b (k r v) (f x)

theorem reflect_sound (ρ : Env Γ Denote) (t : Term Γ a) :
    Represents ρ a (reflect t) (run ρ t) := by cases a <;> rfl

theorem weaken_sound {ρ : Env Γ Denote} {δ : Env Δ Denote} {r : Ren Γ Δ}
    (h : Extends ρ δ r) {v : Value Γ a} {x : Denote a} (hv : Represents ρ a v x) :
    Represents δ a (weaken r a v) x := by
  induction a with
  | bool =>
    cases v with
    | inl t => exact (rename_sound t h).trans hv
    | inr => exact hv
  | product a b left right =>
    cases v with
    | inl t => exact (rename_sound t h).trans hv
    | inr p => exact ⟨left hv.1, right hv.2⟩
  | arrow a b =>
    cases v with
    | inl t => exact (rename_sound t h).trans hv
    | inr k =>
      intro Θ θ s hs
      exact hv θ (fun i => s (r i)) (fun i => (hs (r i)).trans (h i))

theorem reify_sound {ρ : Env Γ Denote} {v : Value Γ a} {x : Denote a}
    (h : Represents ρ a v x) : run ρ (reify a v) = x := by
  induction a generalizing Γ with
  | bool => cases v <;> exact h
  | product a b left right =>
    cases v with
    | inl => exact h
    | inr p => exact Prod.ext (left h.1) (right h.2)
  | arrow a b _ body =>
    cases v with
    | inl => exact h
    | inr k =>
      funext y
      exact body (h (extend ρ y) Var.there (fun _ => rfl) _ _ (reflect_sound _ (.var .here)))

theorem evaluate_sound (t : Term Γ a) {σ : Env Γ (Value Δ)} {ρ : Env Γ Denote} {δ : Env Δ Denote}
    (h : ∀ {b} (i : Var Γ b), Represents δ b (σ i) (ρ i)) :
    Represents δ a (evaluate σ t) (run ρ t) := by
  induction t generalizing Δ with
  | var i => exact h i
  | lit => rfl
  | pair _ _ x y => exact ⟨x h, y h⟩
  | fst t ih =>
    have ht := ih h
    simp only [evaluate, run]
    cases e : evaluate σ t with
    | inl u => rw [e] at ht; rw [← show run δ u = _ from ht]; exact reflect_sound δ (.fst u)
    | inr p => rw [e] at ht; exact ht.1
  | snd t ih =>
    have ht := ih h
    simp only [evaluate, run]
    cases e : evaluate σ t with
    | inl u => rw [e] at ht; rw [← show run δ u = _ from ht]; exact reflect_sound δ (.snd u)
    | inr p => rw [e] at ht; exact ht.2
  | lam body ih =>
    intro Θ θ r hr v x hx
    apply ih
    intro _ i
    cases i with
    | here => exact hx
    | there i => exact weaken_sound hr (h i)
  | app f x hf hx =>
    have hk := hf h
    simp only [evaluate, run]
    cases e : evaluate σ f with
    | inl u =>
      rw [e] at hk
      rw [← show run δ u = _ from hk, ← reify_sound (hx h)]
      exact reflect_sound δ (.app u _)
    | inr k => rw [e] at hk; exact hk δ (fun i => i) (fun _ => rfl) _ _ (hx h)
  | bind x body hx ih =>
    simp only [evaluate, run]
    apply ih
    intro _ i
    cases i with
    | here => exact hx h
    | there i => exact h i
  | branch c t f hc ht hf =>
    have hb := hc h
    simp only [evaluate, run]
    cases e : evaluate σ c with
    | inl u =>
      rw [e] at hb
      rw [← show run δ u = _ from hb, ← reify_sound (ht h), ← reify_sound (hf h)]
      exact reflect_sound δ (.branch u _ _)
    | inr b =>
      rw [e] at hb
      rw [← show b = run ρ c from hb]
      cases b
      · exact hf h
      · exact ht h

theorem normalize_sound (ρ : Env Γ Denote) (t : Term Γ a) : run ρ (normalize t) = run ρ t :=
  reify_sound (evaluate_sound t (fun i => reflect_sound ρ (.var i)))

end Nbe.Kernel
