module Main where

import Prim.TypeError (class Fail, Beside, Quote, Text)

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

stuck :: forall a s. Fail (Beside (Text s) (Quote a)) => Proxy s -> a -> Int
stuck _ _ = 0

wrapperStuck p x = stuck p x
