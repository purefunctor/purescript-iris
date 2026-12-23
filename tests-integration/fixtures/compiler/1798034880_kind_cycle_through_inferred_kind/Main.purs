module Main where

data Signed :: Inferred Int -> Type
data Signed a = Signed

data Inferred a = Inferred (forall (x :: Inferred Int). Signed x)
