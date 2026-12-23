module Main where

type Late = forall k. k -> Type
type LateAfter a = a -> forall k. k -> Type

data Result :: Type -> Late
data Result a b = Result a

data Whole :: LateAfter Type
data Whole a b = Whole a

result :: Result Int "label"
result = Result 0

whole :: Whole Int "label"
whole = Whole 0
