module Main where

foreign import data Tag :: Type -> Type

foreign import data MakeTag :: forall j. j -> Tag j

data Swapped :: forall j. j -> forall k. k -> Tag j -> Type
data Swapped a b tag = Swapped (Swapped b a (MakeTag b))

data Mismatched :: forall j. j -> forall k. k -> Tag j -> Type
data Mismatched a b tag = Mismatched (Mismatched b a (MakeTag a))
