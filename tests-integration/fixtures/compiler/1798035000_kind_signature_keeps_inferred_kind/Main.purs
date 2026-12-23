module Main where

data Inferred a = Inferred (Signed Int)

data Signed :: Type -> Type
data Signed b = Signed (Inferred b)

data Quantified = Quantified (forall a. Inferred a)
