module Main where

foreign import data Constrained :: Missing Int => Type -> Type

type Use = Constrained Int
