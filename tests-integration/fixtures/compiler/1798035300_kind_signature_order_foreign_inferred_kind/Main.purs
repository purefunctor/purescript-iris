module Main where

foreign import data F :: T Int -> Type

data T :: Type -> Type
data T a = T (Inferred Int)

data Inferred a = Inferred (forall (x :: T Int). F x)

data Quantified = Quantified (forall a. Inferred a)
