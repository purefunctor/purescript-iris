module Main where

data Proxy a = Proxy

class Super a f where
  super :: Proxy (f a) -> D f a

class Super a f <= Sub f a where
  sub :: Proxy (f a) -> Int

data D f a = D (Sub f a => Proxy (f a)) | Stop

instance Super Int Array where
  super _ = Stop

instance Sub Array Int where
  sub _ = 1

useSuper :: forall f a. Sub f a => Proxy (f a) -> D f a
useSuper proxy = super proxy

useInstance = useSuper (Proxy :: Proxy (Array Int))
