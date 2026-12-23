module Main where

import Prim.Row (class Cons)

data Dict :: Constraint -> Type
data Dict c = Dict

need :: forall (c :: Constraint). c => Dict c -> Int
need _ = 0

improveGiven :: forall (c :: Type -> Constraint) a. Cons "x" a () (x :: Int) => c a => Dict (c Int) -> Int
improveGiven dict = need dict

improveWanted :: forall (c :: Type -> Constraint) a. Cons "x" a () (x :: Int) => c Int => Dict (c a) -> Int
improveWanted dict = need dict
