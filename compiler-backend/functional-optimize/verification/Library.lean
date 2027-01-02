import Strict

namespace Nbe.Library

open Kernel

inductive Spine (Γ : Context) : Ty → Ty → Type where
  | nil : Spine Γ a a
  | arg : Term Γ a → Spine Γ b c → Spine Γ (.arrow a b) c

def Spine.append : Spine Γ a b → Spine Γ b c → Spine Γ a c
  | .nil, ys => ys
  | .arg x xs, ys => .arg x (xs.append ys)

def Spine.apply : Spine Γ a b → Term Γ a → Term Γ b
  | .nil, f => f
  | .arg x xs, f => xs.apply (.app f x)

theorem apply_append (xs : Spine Γ a b) (ys : Spine Γ b c) (f : Term Γ a) :
    (xs.append ys).apply f = ys.apply (xs.apply f) := by
  induction xs with
  | nil => rfl
  | arg x xs ih => exact ih ys (.app f x)

abbrev Definitions (Γ : Context) := Env Γ (fun a => Option (Term Γ a))

def resolve (defs : Definitions Γ) {a : Ty} (i : Var Γ a) : Value Γ a :=
  match defs i with
  | none => reflect (.var i)
  | some body => evaluate (fun j => reflect (.var j)) body

def Valid (defs : Definitions Γ) (δ : Env Γ Denote) :=
  ∀ {a} (i : Var Γ a) (body : Term Γ a), defs i = some body → run δ body = δ i

theorem resolve_sound {defs : Definitions Γ} {δ : Env Γ Denote} (h : Valid defs δ)
    (i : Var Γ a) : Represents δ a (resolve defs i) (δ i) := by
  unfold resolve
  split
  · exact reflect_sound δ (.var i)
  · rename_i body eq
    exact Eq.mp (congrArg (Represents δ a (evaluate (fun j => reflect (.var j)) body))
      (h i body eq)) (evaluate_sound body (fun j => reflect_sound δ (.var j)))

def optimize (defs : Definitions Γ) (accept : Term Γ a → Bool) (t : Term Γ a) : Term Γ a :=
  let normal := reify a (evaluate (resolve defs) t)
  if accept normal then normal else t

theorem optimize_sound {defs : Definitions Γ} {δ : Env Γ Denote} (h : Valid defs δ)
    (accept : Term Γ a → Bool) (t : Term Γ a) : run δ (optimize defs accept t) = run δ t := by
  simp only [optimize]
  split
  · exact reify_sound (evaluate_sound t (resolve_sound h))
  · rfl

theorem optimize_strict {defs : Definitions Γ} {δ : Env Γ Denote} {ρ : Env Γ Strict.Val}
    (h : Valid defs δ) (related : Strict.Related ρ δ) (accept : Term Γ .bool → Bool)
    (t : Term Γ .bool) : Strict.eval ρ (optimize defs accept t) = Strict.eval ρ t :=
  Strict.transfer related (optimize_sound h accept t)

end Nbe.Library
