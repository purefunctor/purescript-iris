module Main where

data Proxy a = Proxy
data Pair a b = Pair a b

class Fun a b | a -> b where
  fun :: a -> Proxy b

class Give a b where
  give :: a -> Proxy b

instance Fun a b => Give a b where
  give = fun

class Later a b where
  later :: a -> Proxy b

instance Give a b => Later a b where
  later = give

class Tell a where
  tell :: Proxy a -> Int

class Outer a where
  outer :: a -> Int

instance Tell a => Outer (Proxy a) where
  outer = tell

instance Fun (Proxy a) (Proxy a) where
  fun _ = Proxy

class Need a b | a -> b where
  need :: Proxy a -> Proxy b

instance Need a b => Tell (Proxy a) where
  tell _ = 1

same :: forall a. Proxy a -> Proxy a
same proxy = proxy

waiting x = (\proxy -> Pair (outer proxy) (outer proxy)) (later (same x))
