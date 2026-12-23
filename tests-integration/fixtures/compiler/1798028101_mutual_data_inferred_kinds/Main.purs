module Main where

data A a = A (B a) | Stop
data B a = B (A a)

unwrap value = case value of
  A (B inner) -> inner
  Stop -> Stop

wrap value = A (B value)
