module Main where

data Proxy a = Proxy

class C a where
  value :: Proxy a -> Int

type Identity = forall a. a -> a

instance C Identity where
  value _ = 0

polymorphic :: Int
polymorphic = value (Proxy :: Proxy (forall b. b -> b))
