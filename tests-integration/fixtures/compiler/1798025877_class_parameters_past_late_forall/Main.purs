module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

class Leading :: forall k. Type -> k -> Constraint
class Leading a b where
  leading :: a -> Proxy b -> a

instance Leading Int "x" where
  leading a _ = a

useLeading :: Int
useLeading = leading 1 (Proxy :: Proxy "x")

class Late :: Type -> forall k. k -> Constraint
class Late a b where
  late :: a -> Proxy b -> a

instance Late Int "x" where
  late a _ = a

useLate :: Int
useLate = late 1 (Proxy :: Proxy "x")
