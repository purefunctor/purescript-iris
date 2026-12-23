module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data Several :: forall i. i -> forall j. j -> Type -> forall k. k -> Type
data Several a b c d = Several c (Proxy a) (Proxy b) (Proxy d)

several :: Several "a" 1 Int Array
several = Several 0 Proxy Proxy Proxy

fields :: Several "a" 1 Int Array -> { a :: Proxy "a", b :: Proxy 1, c :: Int, d :: Proxy Array }
fields (Several c a b d) = { a, b, c, d }
