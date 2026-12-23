module Main where

import Prim.TypeError (class Warn, Text)

data Proxy (a :: Type) = Proxy
data Box = Box
data Four = Four Int Int Int Int
data Z
data S n

class Tell a where
  tell :: Proxy a -> Int

instance Warn (Text "tell box") => Tell Box where
  tell _ = 1

class Mid a b where
  mid :: Proxy a -> Proxy b -> Int

instance Tell b => Mid Box b where
  mid _ = tell

class OuterMid a b where
  outerMid :: a -> b -> Int

instance Mid a b => OuterMid (Proxy a) (Proxy b) where
  outerMid = mid

class Other a b where
  other :: Proxy a -> Proxy b -> Int

instance Tell b => Other Box b where
  other _ = tell

class OuterOther a b where
  outerOther :: a -> b -> Int

instance Other a b => OuterOther (Proxy a) (Proxy b) where
  outerOther = other

class Fun a b | a -> b where
  fun :: a -> Proxy b

instance Fun Int Box where
  fun _ = Proxy

class Delay n a b where
  delay :: Proxy n -> a -> Proxy b

instance Fun a b => Delay Z a b where
  delay _ = fun

instance Delay n a b => Delay (S n) a b where
  delay _ = delay (Proxy :: Proxy n)

soon :: Proxy (S (S Z))
soon = Proxy

late :: Proxy (S (S (S (S (S (S (S (S (S (S Z))))))))))
late = Proxy

twoParents :: Four
twoParents = (\p q -> Four (outerMid p q) (outerOther p q) (outerMid p q) (outerOther p q)) (delay soon 1) (delay late 2)
