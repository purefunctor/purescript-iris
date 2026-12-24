module Main where

data Same :: forall k. k -> k -> Type
data Same a b = Same

type End j = j -> Type

type K f x = forall j. x -> f j

data D :: forall i. K (K (K End)) i
data D a b c d = D (Same b d)
