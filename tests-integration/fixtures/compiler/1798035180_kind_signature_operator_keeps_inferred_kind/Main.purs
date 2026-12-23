module Main where

data Add :: Type -> Type -> Type
data Add a b = Add (Inferred Int)

infixl 6 type Add as +

data Inferred a = Inferred (Int + Int)

data Quantified = Quantified (forall a. Inferred a)
