module Main where

import Lib (class C, A(..), B(..), Proxy(..), S, toA)

data T

instance C T where
  toA _ = Stop

unwrap value = case value of
  A (B inner) -> inner
  Stop -> Stop

wrap :: S Array -> A Array
wrap fields = A (B fields.a)

useMember :: forall a. C a => Proxy a -> A a
useMember proxy = toA proxy

useInstance = useMember (Proxy :: Proxy T)
