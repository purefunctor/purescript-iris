import Kernel

namespace Nbe.Strict

open Nbe.Kernel

def Val : Ty → Type
  | .bool => Bool
  | .product a b => Val a × Val b
  | .arrow a b => Val a → Option (Val b)

def eval (ρ : Env Γ Val) : Term Γ a → Option (Val a)
  | .var i => some (ρ i)
  | .lit b => some b
  | .pair x y => (eval ρ x).bind fun u => (eval ρ y).bind fun v => some (u, v)
  | .fst t => (eval ρ t).bind fun p => some p.1
  | .snd t => (eval ρ t).bind fun p => some p.2
  | .lam body => some fun x => eval (extend ρ x) body
  | .app f x => (eval ρ f).bind fun k => (eval ρ x).bind k
  | .bind x body => (eval ρ x).bind fun v => eval (extend ρ v) body
  | .branch c t f => (eval ρ c).bind fun b => bif b then eval ρ t else eval ρ f

def Total : (a : Ty) → Val a → Denote a → Prop
  | .bool, v, x => v = x
  | .product a b, v, x => Total a v.1 x.1 ∧ Total b v.2 x.2
  | .arrow a b, k, f => ∀ v x, Total a v x → ∃ w, k v = some w ∧ Total b w (f x)

def Related (ρ : Env Γ Val) (δ : Env Γ Denote) := ∀ {a} (i : Var Γ a), Total a (ρ i) (δ i)

theorem Related.extend {ρ : Env Γ Val} {δ : Env Γ Denote} (h : Related ρ δ)
    {v : Val a} {x : Denote a} (hv : Total a v x) :
    Related (Kernel.extend ρ v) (Kernel.extend δ x) := by
  intro _ i
  cases i with
  | here => exact hv
  | there i => exact h i

theorem eval_total (t : Term Γ a) {ρ : Env Γ Val} {δ : Env Γ Denote} (h : Related ρ δ) :
    ∃ w, eval ρ t = some w ∧ Total a w (run δ t) := by
  induction t with
  | var i => exact ⟨_, rfl, h i⟩
  | lit => exact ⟨_, rfl, rfl⟩
  | pair _ _ x y =>
    obtain ⟨u, eu, hu⟩ := x h
    obtain ⟨v, ev, hv⟩ := y h
    exact ⟨(u, v), by simp [eval, eu, ev], hu, hv⟩
  | fst _ x =>
    obtain ⟨p, ep, hp⟩ := x h
    exact ⟨p.1, by simp [eval, ep], hp.1⟩
  | snd _ x =>
    obtain ⟨p, ep, hp⟩ := x h
    exact ⟨p.2, by simp [eval, ep], hp.2⟩
  | lam _ body => exact ⟨_, rfl, fun _ _ hv => body (h.extend hv)⟩
  | app _ _ f x =>
    obtain ⟨k, ek, hk⟩ := f h
    obtain ⟨v, ev, hv⟩ := x h
    obtain ⟨w, ew, hw⟩ := hk v _ hv
    exact ⟨w, by rw [eval, ek, ev]; exact ew, hw⟩
  | bind _ _ x body =>
    obtain ⟨v, ev, hv⟩ := x h
    obtain ⟨w, ew, hw⟩ := body (h.extend hv)
    exact ⟨w, by simpa [eval, ev] using ew, hw⟩
  | branch _ _ _ c t f =>
    obtain ⟨_, eb, rfl⟩ := c h
    simp only [eval, run, eb]
    cases run δ _
    · exact f h
    · exact t h

theorem observe {ρ : Env Γ Val} {δ : Env Γ Denote} (h : Related ρ δ) (t : Term Γ .bool) :
    eval ρ t = some (run δ t) := by
  obtain ⟨_, e, rfl⟩ := eval_total t h
  exact e

theorem transfer {ρ : Env Γ Val} {δ : Env Γ Denote} (h : Related ρ δ) {t u : Term Γ .bool}
    (e : run δ t = run δ u) : eval ρ t = eval ρ u := by
  rw [observe h, observe h, e]

theorem normalize_strict {ρ : Env Γ Val} {δ : Env Γ Denote} (h : Related ρ δ)
    (t : Term Γ .bool) : eval ρ (normalize t) = eval ρ t :=
  transfer h (normalize_sound δ t)

def unused : Term [.arrow .bool .bool] .bool :=
  .app (.lam (.lit false)) (.app (.var .here) (.lit true))

def diverge : Env [.arrow .bool .bool] Val := extend (fun i => nomatch i) fun _ => none

theorem unused_dropped : normalize unused = .lit false := rfl

theorem unused_differs : eval diverge (normalize unused) = some false ∧ eval diverge unused = none :=
  ⟨rfl, rfl⟩

theorem diverge_unrelated (δ : Env [.arrow .bool .bool] Denote) : ¬ Related diverge δ :=
  fun h => nomatch h .here true true rfl

def section2 (body : Term (b :: a :: Γ) c) : Term Γ (.arrow a (.arrow b c)) := .lam (.lam body)

theorem apply_section (ρ : Env Γ Val) (body : Term (b :: a :: Γ) c) (x : Term Γ a) (y : Term Γ b) :
    eval ρ (.app (.app (section2 body) x) y) =
      (eval ρ x).bind fun u => (eval ρ y).bind fun v => eval (extend (extend ρ u) v) body := by
  simp only [section2, eval]
  cases eval ρ x <;> rfl

theorem partial_section (ρ : Env Γ Val) (body : Term (b :: a :: Γ) c) (x : Term Γ a) :
    eval ρ (.app (section2 body) x) = eval ρ (.bind x (.lam body)) := by
  simp only [section2, eval]
  rfl

def strictOp (stop : Bool) (x y : Term Γ .bool) : Term Γ .bool :=
  .app (.app (section2 (.branch (.var (.there .here))
    (if stop then .lit true else .var .here)
    (if stop then .var .here else .lit false))) x) y

def shortOp (stop : Bool) (x y : Term Γ .bool) : Term Γ .bool :=
  if stop then .branch x (.lit true) y else .branch x y (.lit false)

theorem short_iff (ρ : Env Γ Val) (stop : Bool) (x y : Term Γ .bool) :
    eval ρ (strictOp stop x y) = eval ρ (shortOp stop x y) ↔
      (eval ρ x = some stop → eval ρ y ≠ none) := by
  cases hx : eval ρ x with
  | none => cases stop <;> simp [strictOp, apply_section, shortOp, eval, hx, Option.bind]
  | some b =>
    cases hy : eval ρ y <;> cases b <;> cases stop <;>
      simp [strictOp, apply_section, shortOp, eval, extend, hx, hy, Option.bind] <;>
      first | rfl | intro h; cases h

end Nbe.Strict
