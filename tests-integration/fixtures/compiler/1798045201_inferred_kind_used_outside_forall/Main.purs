module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

foreign import data Any :: forall k (a :: k) (b :: k). Proxy a

data Data (p :: forall k (a :: k). Proxy (Any :: Proxy a) -> Type) x = Data (p x)

data UseData x = UseData (Data Proxy x)

class Class (p :: forall k (a :: k). Proxy (Any :: Proxy a) -> Type) x where
  member :: p x

class Class Proxy x <= UseClass x
