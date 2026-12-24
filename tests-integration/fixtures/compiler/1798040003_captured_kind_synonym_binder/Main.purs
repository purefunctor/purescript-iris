module Main where

type End j = j -> Type
type K f x = forall j. x -> f j

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data E :: forall i. K (K End) i
data E a b c = E (Proxy a) (Proxy b) (Proxy c)
