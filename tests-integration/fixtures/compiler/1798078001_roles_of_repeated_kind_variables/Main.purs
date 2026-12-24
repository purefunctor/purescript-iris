module Main where

import Safe.Coerce (coerce)

foreign import data Indexed :: forall k. k -> Type

data SameKind :: forall k. k -> k -> Type
data SameKind a b = SameKind

type K r = forall k. k -> r

data Second :: K (K Type)
data Second a b = Second (forall c. SameKind b c -> Indexed c)

changeFirst :: Second Int Int -> Second Array Int
changeFirst = coerce

changeSecond :: Second Int Int -> Second Int Array
changeSecond = coerce
