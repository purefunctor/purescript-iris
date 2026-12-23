module Lib where

data Proxy a = Proxy

data A a = A (B a) | Stop
newtype B a = B (A a)

type S a = { a :: A a, b :: C a => B a }

class C a where
  toA :: C a => Proxy a -> A a
