module Main where

import Prim.TypeError (class Warn, Beside, Quote, Text)

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data Pair = Pair Int Int

warned :: forall a. Warn (Beside (Text "careful with ") (Quote a)) => Proxy a -> Int
warned _ = 0

inferred = warned Proxy

declared :: Int
declared = warned Proxy

twice = (\proxy -> Pair (warned proxy) (warned proxy)) Proxy

class Count a where
  count :: a -> Int

instance Count Int where
  count _ = warned Proxy
