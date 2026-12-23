module Main where

data List :: Type -> forall k. k -> Type
data List a b = Nil | Cons a (List a b) (List a "other")

list :: List Int 1
list = Cons 0 Nil (Cons 1 Nil Nil)

data Even :: Type -> forall k. k -> Type
data Even a b = Even a (Odd b)

data Odd :: forall k. k -> Type
data Odd b = Odd (Even Int b) | One

even :: Even Int "label"
even = Even 0 (Odd (Even 1 One))
