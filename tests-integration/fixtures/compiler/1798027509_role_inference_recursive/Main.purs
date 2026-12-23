module Main where

foreign import data Nominal :: Type -> Type

data Phantom a = Phantom (Phantom a)

data Rotate a b c = Stop (Nominal a) | Rotate (Rotate b c a)

data Nested a = Leaf a | Node (Nested (Nominal a))
