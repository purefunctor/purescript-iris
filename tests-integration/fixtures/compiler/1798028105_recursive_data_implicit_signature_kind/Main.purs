module Main where

data Proxy a = Proxy

data A :: forall a. Proxy a -> Type
data A x = A (A x) | Stop

unwrap value = case value of
  A inner -> inner
  Stop -> Stop
