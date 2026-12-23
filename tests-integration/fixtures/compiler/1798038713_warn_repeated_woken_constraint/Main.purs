module Main where

import Prim.TypeError (class Warn, Beside, Quote, Text)

data Proxy a = Proxy

data Pair = Pair Int Int

class Tell a where
  tell :: a -> Int

instance Warn (Beside (Text "tell ") (Quote a)) => Tell (Proxy a) where
  tell _ = 1

class Fun a b | a -> b where
  fun :: a -> Proxy b

instance Fun Int String where
  fun _ = Proxy

class Give a b where
  give :: a -> Proxy b

instance Fun a b => Give a b where
  give = fun

class Later a b where
  later :: a -> Proxy b

instance Give a b => Later a b where
  later = give

known = (\proxy -> Pair (tell proxy) (tell proxy)) (later 1)
