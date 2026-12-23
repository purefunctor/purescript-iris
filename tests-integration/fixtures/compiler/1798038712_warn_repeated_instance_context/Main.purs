module Main where

import Prim.TypeError (class Warn, Beside, Quote, Text)

data Proxy a = Proxy

data Pair = Pair Int Int

class Tell a where
  tell :: a -> Int

instance Warn (Beside (Text "tell ") (Quote a)) => Tell (Proxy a) where
  tell _ = 1

undetermined = (\proxy -> Pair (tell proxy) (tell proxy)) Proxy
