module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data Pair :: forall k. k -> k -> Type
data Pair a b = Pair

foreign import data Any :: forall k (a :: k) (b :: k) (c :: Pair a b). Proxy a

data Recursive :: forall k (a :: k). Proxy (Any :: Proxy a) -> Type
data Recursive p = End | Recursive (Recursive p)
