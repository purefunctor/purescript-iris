module Main where

foreign import data Pair :: Type -> Type -> Type

type role Pair nominal phantom

data Apply f = Apply (f Int)

data First a = First (Apply (Pair a))

data Both a b = Both (Pair a b)
