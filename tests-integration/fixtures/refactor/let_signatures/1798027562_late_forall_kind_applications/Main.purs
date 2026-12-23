module Main where

data Tagged :: Type -> forall k. k -> Type
data Tagged a b = Tagged a

data Several :: forall j. j -> Type -> forall k. k -> Type
data Several a b c = Several b

foreign import data Hidden :: Type -> forall k. Type

tagged :: Tagged Int "label" -> Tagged Int "label"
tagged value =
  let
    same = value
  in
    same

several :: Several "first" Int Array -> Several "first" Int Array
several value =
  let
    same = value
  in
    same

hidden :: Hidden Int -> Hidden Int
hidden value =
  let
    ambiguous = value
  in
    ambiguous
