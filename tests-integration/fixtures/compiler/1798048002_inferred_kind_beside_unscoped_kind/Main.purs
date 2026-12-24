module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

foreign import data Any :: forall k (a :: k) (b :: k). Proxy a

data Data :: Proxy (Proxy :: forall k (a :: k). Proxy (Any :: Proxy a) -> Type) -> forall k (a :: k). Proxy (Any :: Proxy a) -> Type
data Data p q = End | Data (Data p q)
