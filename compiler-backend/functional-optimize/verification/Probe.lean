import Library

open Nbe.Kernel

def slot : Var Γ a → Nat
  | .here => 0
  | .there i => slot i + 1

def render (n : Nat) : Term Γ a → String
  | .var i => s!"v{n - slot i - 1}"
  | .lit b => toString b
  | .pair x y => "({ left: " ++ render n x ++ ", right: " ++ render n y ++ " })"
  | .fst x => render n x ++ ".left"
  | .snd x => render n x ++ ".right"
  | .lam b => s!"(\\v{n} -> {render (n + 1) b})"
  | .app f x => s!"({render n f} {render n x})"
  | .bind x b => s!"(let v{n} = {render n x} in {render (n + 1) b})"
  | .branch c t f => s!"(if {render n c} then {render n t} else {render n f})"

abbrev OpenTerm := Term [.bool, .bool] .bool

def seed : List OpenTerm := [.lit true, .lit false, .var .here, .var (.there .here)]

def inputs := seed ++ seed.flatMap fun x => seed.map fun y => Term.branch x y (.var .here)

def examples (x y : OpenTerm) : List OpenTerm := [
  .app (.lam (.branch (.var .here) (.var (.there .here)) (.var (.there (.there .here))))) x,
  .app (.app (.lam (.lam (.var (.there .here)))) x) y,
  .app (.app (.lam (.lam (.var .here))) x) y,
  .bind (.pair x y) (.branch (.fst (.var .here)) (.snd (.var .here)) (.var (.there .here))),
  .snd (.branch x (.pair y x) (.pair x y)),
  .app (.branch x (.lam (.var .here)) (.lam (.var (.there .here)))) y,
  .app (.lam (.app (.var .here) (.var (.there .here))))
    (.lam (.branch (.var .here) (.lit false) (.lit true))),
  .bind x (.app (.lam (.var (.there .here))) (rename Var.there y))]

def rho (a b : Bool) : Env [.bool, .bool] Denote :=
  extend (extend (fun i => nomatch i) a) b

abbrev WithLibrary : Context := [.arrow .bool .bool, .bool, .bool]

def invert : Term WithLibrary (.arrow .bool .bool) :=
  .lam (.branch (.var .here) (.lit false) (.lit true))

def definitions (visible : Bool) : Nbe.Library.Definitions WithLibrary
  | _, .here => if visible then some invert else none
  | _, .there _ => none

def main : IO Unit := do
  IO.println "module Main where"
  IO.println "import Functions (visible, opaque)"
  IO.println s!"unused :: (Boolean -> Boolean) -> Boolean\nunused v0 = {render 1 Nbe.Strict.unused}"
  let mut i := 0
  for x in inputs do
    for y in seed do
      for t in examples x y do
        IO.println s!"probe{i} :: Boolean -> Boolean -> Boolean\nprobe{i} v0 v1 = {render 2 t}"
        let bits : List Bool := [false, true].flatMap fun a =>
          [false, true].map fun b => run (rho a b) (normalize t)
        IO.println s!"-- {bits}"
        i := i + 1
  for visible in [true, false] do
    let name := if visible then "visible" else "opaque"
    for x in inputs do
      let t : Term WithLibrary .bool := .app (.var .here) (rename Var.there x)
      let normal := Nbe.Library.optimize (definitions visible) (fun _ => true) t
      IO.println s!"probe{i} :: Boolean -> Boolean -> Boolean\nprobe{i} v0 v1 = {name} {render 2 x}"
      let bits : List Bool := [false, true].flatMap fun a =>
        [false, true].map fun b => run (extend (rho a b) (a := .arrow .bool .bool) Bool.not) normal
      IO.println s!"-- {bits}"
      i := i + 1
