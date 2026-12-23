module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data First :: forall k. Proxy k -> Type
data First a = First (forall (x :: Proxy Int) (y :: First x). Second y)

data Second :: forall k (x :: Proxy k). First x -> Type
data Second a = Second
