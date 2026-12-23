module Main where

import Prim.TypeError (class Warn, Beside, Quote, Text)

data Proxy a = Proxy
data Box = Box
data Pair = Pair Int Int

class Tell a where
  tell :: Proxy a -> Int

instance Warn (Text "tell box") => Tell Box where
  tell _ = 1

class Outer a where
  outer :: a -> Int

instance Tell a => Outer (Proxy a) where
  outer = tell

class Fun a b | a -> b where
  fun :: a -> Proxy b

instance Fun Int Box where
  fun _ = Proxy

class Give a b where
  give :: a -> Proxy b

instance Fun a b => Give a b where
  give = fun

class Later a b where
  later :: a -> Proxy b

instance Give a b => Later a b where
  later = give

run1 :: Pair
run1 = (\proxy -> Pair (outer proxy) (outer proxy)) (later 1)
