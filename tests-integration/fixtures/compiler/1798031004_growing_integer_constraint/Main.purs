module Main where

import Prim.Int (class Mul)

data Proxy :: Int -> Type
data Proxy n = Proxy

class C (n :: Int) where
  c :: Proxy n -> Int

instance (Mul n n m, C m) => C n where
  c _ = 0

test :: Int
test = c (Proxy :: Proxy 2)
