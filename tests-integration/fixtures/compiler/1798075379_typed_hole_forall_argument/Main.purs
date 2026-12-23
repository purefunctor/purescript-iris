module Main where

data Proxy a = Proxy

polymorphic :: Proxy (forall a. a -> a) -> Proxy (forall b. b -> b)
polymorphic candidate = ?annotated
