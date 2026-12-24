module Main where

data Same :: forall k. k -> k -> Type
data Same a b = Same

type End j = j -> Type

type K f x = forall j. x -> f j

data D :: forall i. K (K End) i
data D a b c = D (Same b b)

data E :: forall i. K (K End) i
data E a b c = E (Same b c)
