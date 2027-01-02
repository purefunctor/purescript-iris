namespace Nbe.Portable

inductive Ty where
  | bool
  | int
  | product (left right : Ty)
  | sum (left right : Ty)
  | arrow (domain range : Ty)

def Denote : Ty → Type
  | .bool => Bool
  | .int => BitVec 32
  | .product a b => Denote a × Denote b
  | .sum a b => Denote a ⊕ Denote b
  | .arrow a b => Denote a → Denote b

def unreachable : (a : Ty) → Denote a
  | .bool => false
  | .int => (0 : BitVec 32)
  | .product a b => (unreachable a, unreachable b)
  | .sum a _ => .inl (unreachable a)
  | .arrow _ b => fun _ => unreachable b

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
  | bool : Bool → Term Γ .bool
  | int : BitVec 32 → Term Γ .int
  | add : Term Γ .int → Term Γ .int → Term Γ .int
  | mul : Term Γ .int → Term Γ .int → Term Γ .int
  | equal : Term Γ .int → Term Γ .int → Term Γ .bool
  | pair : Term Γ a → Term Γ b → Term Γ (.product a b)
  | fst : Term Γ (.product a b) → Term Γ a
  | snd : Term Γ (.product a b) → Term Γ b
  | left : Term Γ a → Term Γ (.sum a b)
  | right : Term Γ b → Term Γ (.sum a b)
  | isLeft : Term Γ (.sum a b) → Term Γ .bool
  | fromLeft : Term Γ (.sum a b) → Term Γ a
  | fromRight : Term Γ (.sum a b) → Term Γ b
  | lam : Term (a :: Γ) b → Term Γ (.arrow a b)
  | app : Term Γ (.arrow a b) → Term Γ a → Term Γ b
  | bind : Term Γ a → Term (a :: Γ) b → Term Γ b
  | branch : Term Γ .bool → Term Γ a → Term Γ a → Term Γ a
  | fail : Term Γ a

def run (ρ : Env Γ Denote) : Term Γ a → Denote a
  | .var i => ρ i
  | .bool b => b
  | .int n => n
  | .add x y => BitVec.add (run ρ x) (run ρ y)
  | .mul x y => BitVec.mul (run ρ x) (run ρ y)
  | .equal x y => @BEq.beq (BitVec 32) _ (run ρ x) (run ρ y)
  | .pair x y => (run ρ x, run ρ y)
  | .fst t => (run ρ t).1
  | .snd t => (run ρ t).2
  | .left x => .inl (run ρ x)
  | .right y => .inr (run ρ y)
  | .isLeft t => match run ρ t with
    | .inl _ => true
    | .inr _ => false
  | @Term.fromLeft _ a _ t => match run ρ t with
    | .inl x => x
    | .inr _ => unreachable a
  | @Term.fromRight _ _ b t => match run ρ t with
    | .inl _ => unreachable b
    | .inr y => y
  | .lam body => fun x => run (extend ρ x) body
  | .app f x => run ρ f (run ρ x)
  | .bind x body => run (extend ρ (run ρ x)) body
  | .branch c t f => bif run ρ c then run ρ t else run ρ f
  | @Term.fail _ a => unreachable a

abbrev Ren (Γ Δ : Context) := Env Γ (Var Δ)

def under (r : Ren Γ Δ) : Ren (a :: Γ) (a :: Δ) := extend (fun i => .there (r i)) .here

def rename (r : Ren Γ Δ) : Term Γ a → Term Δ a
  | .var i => .var (r i)
  | .bool b => .bool b
  | .int n => .int n
  | .add x y => .add (rename r x) (rename r y)
  | .mul x y => .mul (rename r x) (rename r y)
  | .equal x y => .equal (rename r x) (rename r y)
  | .pair x y => .pair (rename r x) (rename r y)
  | .fst t => .fst (rename r t)
  | .snd t => .snd (rename r t)
  | .left x => .left (rename r x)
  | .right y => .right (rename r y)
  | .isLeft t => .isLeft (rename r t)
  | .fromLeft t => .fromLeft (rename r t)
  | .fromRight t => .fromRight (rename r t)
  | .lam body => .lam (rename (under r) body)
  | .app f x => .app (rename r f) (rename r x)
  | .bind x body => .bind (rename r x) (rename (under r) body)
  | .branch c t f => .branch (rename r c) (rename r t) (rename r f)
  | .fail => .fail

def Value (Γ : Context) : Ty → Type
  | .bool => Term Γ .bool ⊕ Bool
  | .int => Term Γ .int ⊕ BitVec 32
  | .product a b => Term Γ (.product a b) ⊕ (Value Γ a × Value Γ b)
  | .sum a b => Term Γ (.sum a b) ⊕ (Value Γ a ⊕ Value Γ b)
  | .arrow a b => Term Γ (.arrow a b) ⊕ (∀ {Δ}, Ren Γ Δ → Value Δ a → Value Δ b)

def reflect {a} (t : Term Γ a) : Value Γ a := by cases a <;> exact .inl t

def weaken (r : Ren Γ Δ) : (a : Ty) → Value Γ a → Value Δ a
  | .bool, .inl t => .inl (rename r t)
  | .bool, .inr b => .inr b
  | .int, .inl t => .inl (rename r t)
  | .int, .inr n => .inr n
  | .product _ _, .inl t => .inl (rename r t)
  | .product a b, .inr (x, y) => .inr (weaken r a x, weaken r b y)
  | .sum _ _, .inl t => .inl (rename r t)
  | .sum a _, .inr (.inl x) => .inr (.inl (weaken r a x))
  | .sum _ b, .inr (.inr y) => .inr (.inr (weaken r b y))
  | .arrow _ _, .inl t => .inl (rename r t)
  | .arrow _ _, .inr f => .inr fun s => f (fun i => s (r i))

def reify : (a : Ty) → Value Γ a → Term Γ a
  | .bool, .inl t => t
  | .bool, .inr b => .bool b
  | .int, .inl t => t
  | .int, .inr n => .int n
  | .product _ _, .inl t => t
  | .product a b, .inr (x, y) => .pair (reify a x) (reify b y)
  | .sum _ _, .inl t => t
  | .sum a _, .inr (.inl x) => .left (reify a x)
  | .sum _ b, .inr (.inr y) => .right (reify b y)
  | .arrow _ _, .inl t => t
  | .arrow _ b, .inr f => .lam (reify b (f Var.there (reflect (.var .here))))

def integer (operator : BitVec 32 → BitVec 32 → BitVec 32)
    (residual : Term Γ .int → Term Γ .int → Term Γ .int) :
    Value Γ .int → Value Γ .int → Value Γ .int
  | .inr m, .inr n => .inr (operator m n)
  | u, v => .inl (residual (reify .int u) (reify .int v))

def equal : Value Γ .int → Value Γ .int → Value Γ .bool
  | .inr m, .inr n => .inr (m == n)
  | u, v => .inl (.equal (reify .int u) (reify .int v))

def evaluate (σ : Env Γ (Value Δ)) : Term Γ a → Value Δ a
  | .var i => σ i
  | .bool b => .inr b
  | .int n => .inr n
  | .add x y => integer BitVec.add .add (evaluate σ x) (evaluate σ y)
  | .mul x y => integer BitVec.mul .mul (evaluate σ x) (evaluate σ y)
  | .equal x y => equal (evaluate σ x) (evaluate σ y)
  | .pair x y => .inr (evaluate σ x, evaluate σ y)
  | .fst t => match evaluate σ t with
    | .inl u => reflect (.fst u)
    | .inr p => p.1
  | .snd t => match evaluate σ t with
    | .inl u => reflect (.snd u)
    | .inr p => p.2
  | .left x => .inr (.inl (evaluate σ x))
  | .right y => .inr (.inr (evaluate σ y))
  | .isLeft t => match evaluate σ t with
    | .inl u => .inl (.isLeft u)
    | .inr (.inl _) => .inr true
    | .inr (.inr _) => .inr false
  | @Term.fromLeft _ a b t => match evaluate σ t with
    | .inl u => reflect (.fromLeft u)
    | .inr (.inl x) => x
    | .inr (.inr y) => reflect (.fromLeft (reify (.sum a b) (.inr (.inr y))))
  | @Term.fromRight _ a b t => match evaluate σ t with
    | .inl u => reflect (.fromRight u)
    | .inr (.inl x) => reflect (.fromRight (reify (.sum a b) (.inr (.inl x))))
    | .inr (.inr y) => y
  | .lam body => .inr fun r x => evaluate (extend (fun i => weaken r _ (σ i)) x) body
  | .app f x => match evaluate σ f with
    | .inl u => reflect (.app u (reify _ (evaluate σ x)))
    | .inr k => k (fun i => i) (evaluate σ x)
  | .bind x body => evaluate (extend σ (evaluate σ x)) body
  | .branch c t f => match evaluate σ c with
    | .inl u => reflect (.branch u (reify _ (evaluate σ t)) (reify _ (evaluate σ f)))
    | .inr b => bif b then evaluate σ t else evaluate σ f
  | .fail => reflect .fail

def normalize (t : Term Γ a) : Term Γ a := reify a (evaluate (fun i => reflect (.var i)) t)

def Extends (ρ : Env Γ Denote) (δ : Env Δ Denote) (r : Ren Γ Δ) :=
  ∀ {a} (i : Var Γ a), δ (r i) = ρ i

theorem Extends.under {ρ : Env Γ Denote} {δ : Env Δ Denote} {r : Ren Γ Δ}
    (h : Extends ρ δ r) (x : Denote a) : Extends (extend ρ x) (extend δ x) (Portable.under r) := by
  intro _ i
  cases i with
  | here => rfl
  | there i => exact h i

theorem rename_sound (t : Term Γ a) {ρ : Env Γ Denote} {δ : Env Δ Denote} {r : Ren Γ Δ}
    (h : Extends ρ δ r) : run δ (rename r t) = run ρ t := by
  induction t generalizing Δ with
  | var i => exact h i
  | bool | int | fail => rfl
  | add _ _ x y | mul _ _ x y | equal _ _ x y | pair _ _ x y | app _ _ x y =>
    simp only [rename, run, x h, y h] <;> rfl
  | fst _ x | snd _ x | left _ x | right _ x | isLeft _ x | fromLeft _ x | fromRight _ x =>
    simp only [rename, run, x h] <;> rfl
  | lam _ body => funext x; exact body (h.under x)
  | bind _ _ x body => simp only [rename, run, x h]; exact body (h.under _)
  | branch _ _ _ c t f => simp only [rename, run, c h, t h, f h]

def Represents (ρ : Env Γ Denote) : (a : Ty) → Value Γ a → Denote a → Prop
  | .bool, .inl t, x => run ρ t = x
  | .bool, .inr b, x => b = x
  | .int, .inl t, x => run ρ t = x
  | .int, .inr n, x => n = x
  | .product _ _, .inl t, x => run ρ t = x
  | .product a b, .inr (u, v), x => Represents ρ a u x.1 ∧ Represents ρ b v x.2
  | .sum _ _, .inl t, x => run ρ t = x
  | .sum a _, .inr (.inl u), x => ∃ y, x = Sum.inl y ∧ Represents ρ a u y
  | .sum _ b, .inr (.inr v), x => ∃ z, x = Sum.inr z ∧ Represents ρ b v z
  | .arrow _ _, .inl t, x => run ρ t = x
  | .arrow a b, .inr k, f => ∀ {Δ} (δ : Env Δ Denote) (r : Ren Γ Δ), Extends ρ δ r →
      ∀ v x, Represents δ a v x → Represents δ b (k r v) (f x)

theorem reflect_sound (ρ : Env Γ Denote) (t : Term Γ a) :
    Represents ρ a (reflect t) (run ρ t) := by cases a <;> rfl

theorem weaken_sound {ρ : Env Γ Denote} {δ : Env Δ Denote} {r : Ren Γ Δ}
    (h : Extends ρ δ r) {v : Value Γ a} {x : Denote a} (hv : Represents ρ a v x) :
    Represents δ a (weaken r a v) x := by
  induction a with
  | bool | int =>
    cases v with
    | inl t => exact (rename_sound t h).trans hv
    | inr => exact hv
  | product a b left right =>
    cases v with
    | inl t => exact (rename_sound t h).trans hv
    | inr p => exact ⟨left hv.1, right hv.2⟩
  | sum a b left right =>
    cases v with
    | inl t => exact (rename_sound t h).trans hv
    | inr s =>
      cases s with
      | inl u => obtain ⟨y, e, hy⟩ := hv; exact ⟨y, e, left hy⟩
      | inr u => obtain ⟨z, e, hz⟩ := hv; exact ⟨z, e, right hz⟩
  | arrow a b =>
    cases v with
    | inl t => exact (rename_sound t h).trans hv
    | inr k =>
      intro Θ θ s hs
      exact hv θ (fun i => s (r i)) (fun i => (hs (r i)).trans (h i))

theorem reify_sound {ρ : Env Γ Denote} {v : Value Γ a} {x : Denote a}
    (h : Represents ρ a v x) : run ρ (reify a v) = x := by
  induction a generalizing Γ with
  | bool | int => cases v <;> exact h
  | product a b left right =>
    cases v with
    | inl => exact h
    | inr p => exact Prod.ext (left h.1) (right h.2)
  | sum a b left right =>
    cases v with
    | inl => exact h
    | inr s =>
      cases s with
      | inl u => obtain ⟨y, rfl, hy⟩ := h; exact congrArg Sum.inl (left hy)
      | inr u => obtain ⟨z, rfl, hz⟩ := h; exact congrArg Sum.inr (right hz)
  | arrow a b _ body =>
    cases v with
    | inl => exact h
    | inr k =>
      funext y
      exact body (h (extend ρ y) Var.there (fun _ => rfl) _ _ (reflect_sound _ (.var .here)))

theorem residual_sound {δ : Env Δ Denote} (t : Term Δ a) {x : Denote a} (e : run δ t = x) :
    Represents δ a (reflect t) x := e ▸ reflect_sound δ t

theorem integer_sound {δ : Env Δ Denote} {operator : BitVec 32 → BitVec 32 → BitVec 32}
    {residual : Term Δ .int → Term Δ .int → Term Δ .int}
    (hr : ∀ x y, run δ (residual x y) = operator (run δ x) (run δ y))
    {u v : Value Δ .int} {m n : BitVec 32} (hu : Represents δ .int u m)
    (hv : Represents δ .int v n) :
    Represents δ .int (integer operator residual u v) (operator m n) := by
  have fallback : run δ (residual (reify .int u) (reify .int v)) = operator m n := by
    rw [hr, reify_sound hu, reify_sound hv]
  cases u with
  | inl => exact fallback
  | inr m' =>
    cases v with
    | inl => exact fallback
    | inr n' =>
      simp only [Represents] at hu hv
      subst hu hv
      rfl

theorem equal_sound {δ : Env Δ Denote} {u v : Value Δ .int} {m n : BitVec 32}
    (hu : Represents δ .int u m) (hv : Represents δ .int v n) :
    Represents δ .bool (equal u v) (m == n) := by
  have fallback : run δ (.equal (reify .int u) (reify .int v)) = (m == n) := by
    simp only [run, reify_sound hu, reify_sound hv] <;> rfl
  cases u with
  | inl => exact fallback
  | inr m' =>
    cases v with
    | inl => exact fallback
    | inr n' =>
      simp only [Represents] at hu hv
      subst hu hv
      rfl

theorem evaluate_sound (t : Term Γ a) {σ : Env Γ (Value Δ)} {ρ : Env Γ Denote} {δ : Env Δ Denote}
    (h : ∀ {b} (i : Var Γ b), Represents δ b (σ i) (ρ i)) :
    Represents δ a (evaluate σ t) (run ρ t) := by
  induction t generalizing Δ with
  | var i => exact h i
  | bool | int => rfl
  | add _ _ x y => exact integer_sound (fun _ _ => rfl) (x h) (y h)
  | mul _ _ x y => exact integer_sound (fun _ _ => rfl) (x h) (y h)
  | equal _ _ x y => exact equal_sound (x h) (y h)
  | pair _ _ x y => exact ⟨x h, y h⟩
  | fst t ih =>
    have ht := ih h
    simp only [evaluate, run]
    cases e : evaluate σ t with
    | inl u => rw [e] at ht; exact residual_sound (.fst u) (congrArg Prod.fst ht)
    | inr p => rw [e] at ht; exact ht.1
  | snd t ih =>
    have ht := ih h
    simp only [evaluate, run]
    cases e : evaluate σ t with
    | inl u => rw [e] at ht; exact residual_sound (.snd u) (congrArg Prod.snd ht)
    | inr p => rw [e] at ht; exact ht.2
  | left _ x => exact ⟨_, rfl, x h⟩
  | right _ x => exact ⟨_, rfl, x h⟩
  | isLeft t ih =>
    have ht := ih h
    simp only [evaluate, run]
    cases e : evaluate σ t with
    | inl u =>
      rw [e] at ht
      have hu : run δ u = run ρ t := ht
      exact residual_sound (.isLeft u) (by simp only [run, hu])
    | inr s =>
      rw [e] at ht
      cases s with
      | inl _ => obtain ⟨_, ey, _⟩ := ht; rw [ey]; rfl
      | inr _ => obtain ⟨_, ez, _⟩ := ht; rw [ez]; rfl
  | fromLeft t ih =>
    have ht := ih h
    simp only [evaluate, run]
    cases e : evaluate σ t with
    | inl u =>
      rw [e] at ht
      have hu : run δ u = run ρ t := ht
      exact residual_sound (.fromLeft u) (by simp only [run, hu])
    | inr s =>
      rw [e] at ht
      have hx := reify_sound ht
      cases s with
      | inl _ => obtain ⟨_, ey, hy⟩ := ht; rw [ey]; exact hy
      | inr _ => exact residual_sound _ (by simp only [run, hx])
  | fromRight t ih =>
    have ht := ih h
    simp only [evaluate, run]
    cases e : evaluate σ t with
    | inl u =>
      rw [e] at ht
      have hu : run δ u = run ρ t := ht
      exact residual_sound (.fromRight u) (by simp only [run, hu])
    | inr s =>
      rw [e] at ht
      have hx := reify_sound ht
      cases s with
      | inl _ => exact residual_sound _ (by simp only [run, hx])
      | inr _ => obtain ⟨_, ez, hz⟩ := ht; rw [ez]; exact hz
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
      have hu : run δ u = run ρ f := hk
      exact residual_sound (.app u _) (by simp only [run, hu, reify_sound (hx h)])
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
      have hu : run δ u = run ρ c := hb
      exact residual_sound (.branch u _ _)
        (by simp only [run, hu, reify_sound (ht h), reify_sound (hf h)])
    | inr b =>
      rw [e] at hb
      rw [← show b = run ρ c from hb]
      cases b
      · exact hf h
      · exact ht h
  | fail => exact reflect_sound δ .fail

theorem normalize_sound (ρ : Env Γ Denote) (t : Term Γ a) : run ρ (normalize t) = run ρ t :=
  reify_sound (evaluate_sound t (fun i => reflect_sound ρ (.var i)))

def FailFree : Term Γ a → Prop
  | .var _ | .bool _ | .int _ => True
  | .add x y | .mul x y | .equal x y | .pair x y | .app x y => FailFree x ∧ FailFree y
  | .fst t | .snd t | .left t | .right t | .isLeft t | .fromLeft t | .fromRight t => FailFree t
  | .lam body => FailFree body
  | .bind x body => FailFree x ∧ FailFree body
  | .branch c t f => FailFree c ∧ FailFree t ∧ FailFree f
  | .fail => False

theorem rename_failFree (r : Ren Γ Δ) {t : Term Γ a} (h : FailFree t) : FailFree (rename r t) := by
  induction t generalizing Δ with
  | var | bool | int => trivial
  | add _ _ x y | mul _ _ x y | equal _ _ x y | pair _ _ x y | app _ _ x y =>
    exact ⟨x r h.1, y r h.2⟩
  | fst _ x | snd _ x | left _ x | right _ x | isLeft _ x | fromLeft _ x | fromRight _ x =>
    exact x r h
  | lam _ body => exact body (under r) h
  | bind _ _ x body => exact ⟨x r h.1, body (under r) h.2⟩
  | branch _ _ _ c t f => exact ⟨c r h.1, t r h.2.1, f r h.2.2⟩
  | fail => exact h.elim

def Clean : (a : Ty) → Value Γ a → Prop
  | .bool, .inl t | .int, .inl t | .product _ _, .inl t | .sum _ _, .inl t | .arrow _ _, .inl t =>
    FailFree t
  | .bool, .inr _ | .int, .inr _ => True
  | .product a b, .inr (u, v) => Clean a u ∧ Clean b v
  | .sum a _, .inr (.inl u) => Clean a u
  | .sum _ b, .inr (.inr v) => Clean b v
  | .arrow a b, .inr k => ∀ {Δ} (r : Ren Γ Δ) v, Clean a v → Clean b (k r v)

theorem reflect_clean {t : Term Γ a} (h : FailFree t) : Clean a (reflect t) := by
  cases a <;> exact h

theorem weaken_clean (r : Ren Γ Δ) {v : Value Γ a} (h : Clean a v) : Clean a (weaken r a v) := by
  induction a with
  | bool | int => cases v with
    | inl t => exact rename_failFree r h
    | inr => trivial
  | product a b left right => cases v with
    | inl t => exact rename_failFree r h
    | inr p => exact ⟨left h.1, right h.2⟩
  | sum a b left right => cases v with
    | inl t => exact rename_failFree r h
    | inr s => cases s with
      | inl u => exact left h
      | inr u => exact right h
  | arrow a b => cases v with
    | inl t => exact rename_failFree r h
    | inr k => exact fun s => h (fun i => s (r i))

theorem reify_clean {v : Value Γ a} (h : Clean a v) : FailFree (reify a v) := by
  induction a generalizing Γ with
  | bool | int => cases v with
    | inl => exact h
    | inr => trivial
  | product a b left right => cases v with
    | inl => exact h
    | inr p => exact ⟨left h.1, right h.2⟩
  | sum a b left right => cases v with
    | inl => exact h
    | inr s => cases s with
      | inl u => exact left h
      | inr u => exact right h
  | arrow a b _ body => cases v with
    | inl => exact h
    | inr k => exact body (h Var.there _ (reflect_clean (a := a) (t := .var .here) trivial))

theorem integer_clean {operator : BitVec 32 → BitVec 32 → BitVec 32}
    {residual : Term Δ .int → Term Δ .int → Term Δ .int}
    (hr : ∀ x y, FailFree x → FailFree y → FailFree (residual x y))
    {u v : Value Δ .int} (hu : Clean .int u) (hv : Clean .int v) :
    Clean .int (integer operator residual u v) := by
  cases u <;> cases v <;> first | trivial | exact hr _ _ (reify_clean hu) (reify_clean hv)

theorem equal_clean {u v : Value Δ .int} (hu : Clean .int u) (hv : Clean .int v) :
    Clean .bool (equal u v) := by
  cases u <;> cases v <;> first | trivial | exact ⟨reify_clean hu, reify_clean hv⟩

theorem evaluate_clean {t : Term Γ a} (ht : FailFree t) {σ : Env Γ (Value Δ)}
    (h : ∀ {b} (i : Var Γ b), Clean b (σ i)) : Clean a (evaluate σ t) := by
  induction t generalizing Δ with
  | var i => exact h i
  | bool | int => trivial
  | add _ _ x y =>
    exact integer_clean (residual := .add) (fun _ _ hx hy => by exact ⟨hx, hy⟩)
      (x ht.1 h) (y ht.2 h)
  | mul _ _ x y =>
    exact integer_clean (residual := .mul) (fun _ _ hx hy => by exact ⟨hx, hy⟩)
      (x ht.1 h) (y ht.2 h)
  | equal _ _ x y => exact equal_clean (x ht.1 h) (y ht.2 h)
  | pair _ _ x y => exact ⟨x ht.1 h, y ht.2 h⟩
  | fst t ih | snd t ih =>
    have hc := ih ht h
    simp only [evaluate]
    cases e : evaluate σ t with
    | inl u => rw [e] at hc; exact reflect_clean hc
    | inr p => rw [e] at hc; first | exact hc.1 | exact hc.2
  | left _ x | right _ x => exact x ht h
  | isLeft t ih =>
    have hc := ih ht h
    simp only [evaluate]
    cases e : evaluate σ t with
    | inl u => rw [e] at hc; exact hc
    | inr s => cases s <;> trivial
  | fromLeft t ih | fromRight t ih =>
    have hc := ih ht h
    simp only [evaluate]
    cases e : evaluate σ t with
    | inl u => rw [e] at hc; exact reflect_clean hc
    | inr s =>
      rw [e] at hc
      cases s with
      | inl _ => first | exact hc | exact reflect_clean (reify_clean (a := .sum _ _) hc)
      | inr _ => first | exact hc | exact reflect_clean (reify_clean (a := .sum _ _) hc)
  | lam body ih =>
    intro Θ r v hv
    apply ih ht
    intro _ i
    cases i with
    | here => exact hv
    | there i => exact weaken_clean r (h i)
  | app f x hf hx =>
    have hk := hf ht.1 h
    simp only [evaluate]
    cases e : evaluate σ f with
    | inl u => rw [e] at hk; exact reflect_clean ⟨hk, reify_clean (hx ht.2 h)⟩
    | inr k => rw [e] at hk; exact hk (fun i => i) _ (hx ht.2 h)
  | bind x body hx ih =>
    apply ih ht.2
    intro _ i
    cases i with
    | here => exact hx ht.1 h
    | there i => exact h i
  | branch c t f hc ht' hf =>
    have hb := hc ht.1 h
    simp only [evaluate]
    cases e : evaluate σ c with
    | inl u =>
      rw [e] at hb
      exact reflect_clean ⟨hb, reify_clean (ht' ht.2.1 h), reify_clean (hf ht.2.2 h)⟩
    | inr b =>
      cases b
      · exact hf ht.2.2 h
      · exact ht' ht.2.1 h
  | fail => exact ht.elim

theorem normalize_failFree {t : Term Γ a} (h : FailFree t) : FailFree (normalize t) :=
  reify_clean (evaluate_clean h (fun _ => reflect_clean trivial))

def Val : Ty → Type
  | .bool => Bool
  | .int => BitVec 32
  | .product a b => Val a × Val b
  | .sum a b => Val a ⊕ Val b
  | .arrow a b => Val a → Option (Val b)

def unreachableVal : (a : Ty) → Val a
  | .bool => false
  | .int => (0 : BitVec 32)
  | .product a b => (unreachableVal a, unreachableVal b)
  | .sum a _ => .inl (unreachableVal a)
  | .arrow _ b => fun _ => some (unreachableVal b)

def eval (ρ : Env Γ Val) : Term Γ a → Option (Val a)
  | .var i => some (ρ i)
  | .bool b => some b
  | .int n => some n
  | .add x y => (eval ρ x).bind fun m => (eval ρ y).bind fun n => some (BitVec.add m n)
  | .mul x y => (eval ρ x).bind fun m => (eval ρ y).bind fun n => some (BitVec.mul m n)
  | .equal x y =>
    (eval ρ x).bind fun m => (eval ρ y).bind fun n => some (@BEq.beq (BitVec 32) _ m n)
  | .pair x y => (eval ρ x).bind fun u => (eval ρ y).bind fun v => some (u, v)
  | .fst t => (eval ρ t).bind fun p => some p.1
  | .snd t => (eval ρ t).bind fun p => some p.2
  | .left x => (eval ρ x).bind fun u => some (.inl u)
  | .right y => (eval ρ y).bind fun v => some (.inr v)
  | .isLeft t => (eval ρ t).bind fun
    | .inl _ => some true
    | .inr _ => some false
  | @Term.fromLeft _ a _ t => (eval ρ t).bind fun
    | .inl x => some x
    | .inr _ => some (unreachableVal a)
  | @Term.fromRight _ _ b t => (eval ρ t).bind fun
    | .inl _ => some (unreachableVal b)
    | .inr y => some y
  | .lam body => some fun x => eval (extend ρ x) body
  | .app f x => (eval ρ f).bind fun k => (eval ρ x).bind k
  | .bind x body => (eval ρ x).bind fun v => eval (extend ρ v) body
  | .branch c t f => (eval ρ c).bind fun b => bif b then eval ρ t else eval ρ f
  | .fail => none

def Total : (a : Ty) → Val a → Denote a → Prop
  | .bool, v, x => v = x
  | .int, v, x => v = x
  | .product a b, v, x => Total a v.1 x.1 ∧ Total b v.2 x.2
  | .sum a b, v, x =>
    (∃ u y, v = .inl u ∧ x = .inl y ∧ Total a u y) ∨
    (∃ u y, v = .inr u ∧ x = .inr y ∧ Total b u y)
  | .arrow a b, k, f => ∀ v x, Total a v x → ∃ w, k v = some w ∧ Total b w (f x)

theorem unreachable_total : (a : Ty) → Total a (unreachableVal a) (unreachable a)
  | .bool | .int => rfl
  | .product a b => ⟨unreachable_total a, unreachable_total b⟩
  | .sum a _ => .inl ⟨_, _, rfl, rfl, unreachable_total a⟩
  | .arrow _ b => fun _ _ _ => ⟨_, rfl, unreachable_total b⟩

def Related (ρ : Env Γ Val) (δ : Env Γ Denote) := ∀ {a} (i : Var Γ a), Total a (ρ i) (δ i)

theorem Related.extend {ρ : Env Γ Val} {δ : Env Γ Denote} (h : Related ρ δ)
    {v : Val a} {x : Denote a} (hv : Total a v x) :
    Related (Portable.extend ρ v) (Portable.extend δ x) := by
  intro _ i
  cases i with
  | here => exact hv
  | there i => exact h i

theorem eval_total {t : Term Γ a} (ht : FailFree t) {ρ : Env Γ Val} {δ : Env Γ Denote}
    (h : Related ρ δ) : ∃ w, eval ρ t = some w ∧ Total a w (run δ t) := by
  induction t with
  | var i => exact ⟨_, rfl, h i⟩
  | bool | int => exact ⟨_, rfl, rfl⟩
  | add _ _ x y =>
    obtain ⟨m, em, rfl⟩ := x ht.1 h
    obtain ⟨n, en, rfl⟩ := y ht.2 h
    exact ⟨BitVec.add _ _, by rw [eval, em, en]; rfl, rfl⟩
  | mul _ _ x y =>
    obtain ⟨m, em, rfl⟩ := x ht.1 h
    obtain ⟨n, en, rfl⟩ := y ht.2 h
    exact ⟨BitVec.mul _ _, by rw [eval, em, en]; rfl, rfl⟩
  | equal _ _ x y =>
    obtain ⟨m, em, rfl⟩ := x ht.1 h
    obtain ⟨n, en, rfl⟩ := y ht.2 h
    exact ⟨_, by rw [eval, em, en]; rfl, rfl⟩
  | pair _ _ x y =>
    obtain ⟨u, eu, hu⟩ := x ht.1 h
    obtain ⟨v, ev, hv⟩ := y ht.2 h
    exact ⟨(u, v), by simp [eval, eu, ev], hu, hv⟩
  | fst _ x =>
    obtain ⟨p, ep, hp⟩ := x ht h
    exact ⟨p.1, by simp [eval, ep], hp.1⟩
  | snd _ x =>
    obtain ⟨p, ep, hp⟩ := x ht h
    exact ⟨p.2, by simp [eval, ep], hp.2⟩
  | left _ x =>
    obtain ⟨u, eu, hu⟩ := x ht h
    exact ⟨.inl u, by simp [eval, eu], .inl ⟨_, _, rfl, rfl, hu⟩⟩
  | right _ x =>
    obtain ⟨u, eu, hu⟩ := x ht h
    exact ⟨.inr u, by simp [eval, eu], .inr ⟨_, _, rfl, rfl, hu⟩⟩
  | isLeft _ x =>
    obtain ⟨s, es, hs⟩ := x ht h
    rcases hs with ⟨u, y, rfl, ey, _⟩ | ⟨u, y, rfl, ey, _⟩
    · exact ⟨true, by rw [eval, es]; rfl, by show true = _; rw [run, ey]⟩
    · exact ⟨false, by rw [eval, es]; rfl, by show false = _; rw [run, ey]⟩
  | fromLeft _ x =>
    obtain ⟨s, es, hs⟩ := x ht h
    rcases hs with ⟨u, y, rfl, ey, hu⟩ | ⟨u, y, rfl, ey, _⟩
    · exact ⟨u, by rw [eval, es]; rfl, by rw [run, ey]; exact hu⟩
    · exact ⟨_, by rw [eval, es]; rfl, by rw [run, ey]; exact unreachable_total _⟩
  | fromRight _ x =>
    obtain ⟨s, es, hs⟩ := x ht h
    rcases hs with ⟨u, y, rfl, ey, _⟩ | ⟨u, y, rfl, ey, hu⟩
    · exact ⟨_, by rw [eval, es]; rfl, by rw [run, ey]; exact unreachable_total _⟩
    · exact ⟨u, by rw [eval, es]; rfl, by rw [run, ey]; exact hu⟩
  | lam _ body => exact ⟨_, rfl, fun _ _ hv => body ht (h.extend hv)⟩
  | app _ _ f x =>
    obtain ⟨k, ek, hk⟩ := f ht.1 h
    obtain ⟨v, ev, hv⟩ := x ht.2 h
    obtain ⟨w, ew, hw⟩ := hk v _ hv
    exact ⟨w, by rw [eval, ek, ev]; exact ew, hw⟩
  | bind _ _ x body =>
    obtain ⟨v, ev, hv⟩ := x ht.1 h
    obtain ⟨w, ew, hw⟩ := body ht.2 (h.extend hv)
    exact ⟨w, by simpa [eval, ev] using ew, hw⟩
  | branch _ _ _ c t f =>
    obtain ⟨_, eb, rfl⟩ := c ht.1 h
    simp only [eval, run, eb]
    cases run δ _
    · exact f ht.2.2 h
    · exact t ht.2.1 h
  | fail => exact ht.elim

theorem observe {ρ : Env Γ Val} {δ : Env Γ Denote} (h : Related ρ δ) {t : Term Γ .bool}
    (ht : FailFree t) : eval ρ t = some (run δ t) := by
  obtain ⟨_, e, rfl⟩ := eval_total ht h
  exact e

theorem normalize_strict {ρ : Env Γ Val} {δ : Env Γ Denote} (h : Related ρ δ)
    {t : Term Γ .bool} (ht : FailFree t) : eval ρ (normalize t) = eval ρ t := by
  rw [observe h (normalize_failFree ht), observe h ht, normalize_sound]

theorem unused_fail_dropped :
    eval (Γ := []) (fun i => nomatch i) (.bind (.fail (a := .int)) (.bool true)) = none ∧
    eval (Γ := []) (fun i => nomatch i) (normalize (.bind (.fail (a := .int)) (.bool true))) =
      some true := ⟨rfl, rfl⟩

abbrev Definitions (Γ : Context) := Env Γ (fun a => Option (Term Γ a))

def resolve (definitions : Definitions Γ) {a : Ty} (i : Var Γ a) : Value Γ a :=
  match definitions i with
  | none => reflect (.var i)
  | some body => evaluate (fun j => reflect (.var j)) body

def Valid (definitions : Definitions Γ) (δ : Env Γ Denote) :=
  ∀ {a} (i : Var Γ a) (body : Term Γ a), definitions i = some body → run δ body = δ i

def Safe (definitions : Definitions Γ) :=
  ∀ {a} (i : Var Γ a) (body : Term Γ a), definitions i = some body → FailFree body

theorem resolve_sound {definitions : Definitions Γ} {δ : Env Γ Denote} (h : Valid definitions δ)
    (i : Var Γ a) : Represents δ a (resolve definitions i) (δ i) := by
  unfold resolve
  split
  · exact reflect_sound δ (.var i)
  · rename_i body e
    have hr := evaluate_sound body (ρ := δ) (fun j => reflect_sound δ (.var j))
    rw [h i body e] at hr
    exact hr

theorem resolve_clean {definitions : Definitions Γ} (h : Safe definitions) (i : Var Γ a) :
    Clean a (resolve definitions i) := by
  unfold resolve
  split
  · exact reflect_clean trivial
  · rename_i body e
    exact evaluate_clean (h i body e) (fun _ => reflect_clean trivial)

def optimize (definitions : Definitions Γ) (accept : Term Γ a → Bool) (t : Term Γ a) :
    Term Γ a :=
  let normal := reify a (evaluate (resolve definitions) t)
  if accept normal then normal else t

theorem optimize_sound {definitions : Definitions Γ} {δ : Env Γ Denote}
    (h : Valid definitions δ) (accept : Term Γ a → Bool) (t : Term Γ a) :
    run δ (optimize definitions accept t) = run δ t := by
  simp only [optimize]
  split
  · exact reify_sound (evaluate_sound t (resolve_sound h))
  · rfl

theorem optimize_failFree {definitions : Definitions Γ} (h : Safe definitions)
    (accept : Term Γ a → Bool) {t : Term Γ a} (ht : FailFree t) :
    FailFree (optimize definitions accept t) := by
  simp only [optimize]
  split
  · exact reify_clean (evaluate_clean ht (resolve_clean h))
  · exact ht

theorem optimize_strict {definitions : Definitions Γ} {δ : Env Γ Denote} {ρ : Env Γ Val}
    (valid : Valid definitions δ) (safe : Safe definitions) (related : Related ρ δ)
    (accept : Term Γ .bool → Bool) {t : Term Γ .bool} (ht : FailFree t) :
    eval ρ (optimize definitions accept t) = eval ρ t := by
  rw [observe related (optimize_failFree safe accept ht), observe related ht,
    optimize_sound valid]

def Approx : (a : Ty) → Val a → Denote a → Prop
  | .bool, v, x => v = x
  | .int, v, x => v = x
  | .product a b, v, x => Approx a v.1 x.1 ∧ Approx b v.2 x.2
  | .sum a b, v, x =>
    (∃ u y, v = .inl u ∧ x = .inl y ∧ Approx a u y) ∨
    (∃ u y, v = .inr u ∧ x = .inr y ∧ Approx b u y)
  | .arrow a b, k, f => ∀ v x, Approx a v x → ∀ w, k v = some w → Approx b w (f x)

theorem unreachable_approx : (a : Ty) → Approx a (unreachableVal a) (unreachable a)
  | .bool | .int => rfl
  | .product a b => ⟨unreachable_approx a, unreachable_approx b⟩
  | .sum a _ => .inl ⟨_, _, rfl, rfl, unreachable_approx a⟩
  | .arrow _ b => fun _ _ _ _ e => Option.some.inj e ▸ unreachable_approx b

def Approximates (ρ : Env Γ Val) (δ : Env Γ Denote) := ∀ {a} (i : Var Γ a), Approx a (ρ i) (δ i)

theorem Approximates.extend {ρ : Env Γ Val} {δ : Env Γ Denote} (h : Approximates ρ δ)
    {v : Val a} {x : Denote a} (hv : Approx a v x) :
    Approximates (Portable.extend ρ v) (Portable.extend δ x) := by
  intro _ i
  cases i with
  | here => exact hv
  | there i => exact h i

theorem eval_approx (t : Term Γ a) {ρ : Env Γ Val} {δ : Env Γ Denote} (h : Approximates ρ δ)
    {w : Val a} (e : eval ρ t = some w) : Approx a w (run δ t) := by
  induction t with
  | var i => exact Option.some.inj e ▸ h i
  | bool | int => exact (Option.some.inj e).symm
  | add _ _ x y | mul _ _ x y | equal _ _ x y =>
    simp only [eval, Option.bind_eq_some_iff] at e
    obtain ⟨m, em, n, en, ew⟩ := e
    cases ew
    have hm : m = _ := x h em
    have hn : n = _ := y h en
    subst hm hn
    rfl
  | pair _ _ x y =>
    simp only [eval, Option.bind_eq_some_iff] at e
    obtain ⟨u, eu, v, ev, ew⟩ := e
    cases ew
    exact ⟨x h eu, y h ev⟩
  | fst _ x | snd _ x =>
    simp only [eval, Option.bind_eq_some_iff] at e
    obtain ⟨p, ep, ew⟩ := e
    cases ew
    first | exact (x h ep).1 | exact (x h ep).2
  | left _ x =>
    simp only [eval, Option.bind_eq_some_iff] at e
    obtain ⟨u, eu, ew⟩ := e
    cases ew
    exact .inl ⟨_, _, rfl, rfl, x h eu⟩
  | right _ x =>
    simp only [eval, Option.bind_eq_some_iff] at e
    obtain ⟨u, eu, ew⟩ := e
    cases ew
    exact .inr ⟨_, _, rfl, rfl, x h eu⟩
  | isLeft _ x =>
    simp only [eval, Option.bind_eq_some_iff] at e
    obtain ⟨s, es, e⟩ := e
    rcases x h es with ⟨u, y, rfl, ey, _⟩ | ⟨u, y, rfl, ey, _⟩
    · exact (Option.some.inj e).symm.trans (by rw [run, ey])
    · exact (Option.some.inj e).symm.trans (by rw [run, ey])
  | fromLeft _ x =>
    simp only [eval, Option.bind_eq_some_iff] at e
    obtain ⟨s, es, e⟩ := e
    rcases x h es with ⟨u, y, rfl, ey, hu⟩ | ⟨u, y, rfl, ey, _⟩
    · rw [run, ey]; exact Option.some.inj e ▸ hu
    · rw [run, ey]; exact Option.some.inj e ▸ unreachable_approx _
  | fromRight _ x =>
    simp only [eval, Option.bind_eq_some_iff] at e
    obtain ⟨s, es, e⟩ := e
    rcases x h es with ⟨u, y, rfl, ey, _⟩ | ⟨u, y, rfl, ey, hu⟩
    · rw [run, ey]; exact Option.some.inj e ▸ unreachable_approx _
    · rw [run, ey]; exact Option.some.inj e ▸ hu
  | lam _ body =>
    simp only [eval] at e
    cases e
    exact fun _ _ hv _ ew => body (h.extend hv) ew
  | app function _ f x =>
    rw [eval] at e
    cases ek : eval ρ function with
    | none => rw [ek] at e; cases e
    | some k =>
      rw [ek, Option.bind_some] at e
      cases ev : eval ρ _ with
      | none => rw [ev] at e; cases e
      | some v =>
        rw [ev] at e
        exact f h ek v _ (x h ev) _ e
  | bind _ _ x body =>
    simp only [eval, Option.bind_eq_some_iff] at e
    obtain ⟨v, ev, ew⟩ := e
    exact body (h.extend (x h ev)) ew
  | branch _ _ _ c t f =>
    simp only [eval, Option.bind_eq_some_iff] at e
    obtain ⟨b, eb, ew⟩ := e
    have hb : b = _ := c h eb
    subst hb
    simp only [run]
    cases hc : run δ _ <;> rw [hc] at ew
    · exact f h ew
    · exact t h ew
  | fail => cases e

theorem normalize_agrees {ρ : Env Γ Val} {δ : Env Γ Denote} (h : Approximates ρ δ)
    {t : Term Γ .bool} {v w : Bool} (original : eval ρ t = some v)
    (normalized : eval ρ (normalize t) = some w) : w = v := by
  have hv : v = run δ t := eval_approx t h original
  have hw : w = run δ (normalize t) := eval_approx _ h normalized
  rw [hv, hw, normalize_sound]

theorem optimize_agrees {definitions : Definitions Γ} {δ : Env Γ Denote} {ρ : Env Γ Val}
    (valid : Valid definitions δ) (h : Approximates ρ δ) (accept : Term Γ .bool → Bool)
    {t : Term Γ .bool} {v w : Bool} (original : eval ρ t = some v)
    (optimized : eval ρ (optimize definitions accept t) = some w) : w = v := by
  have hv : v = run δ t := eval_approx t h original
  have hw : w = run δ (optimize definitions accept t) := eval_approx _ h optimized
  rw [hv, hw, optimize_sound valid]

end Nbe.Portable
