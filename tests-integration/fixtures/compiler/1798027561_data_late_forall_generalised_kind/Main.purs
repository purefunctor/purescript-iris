module Main where

data Proxy a = Proxy

data Stream :: Type -> forall a. Proxy a -> Type
data Stream t x = Next t (Stream t x) | Stop

next value = case value of
  Next _ rest -> rest
  Stop -> Stop
