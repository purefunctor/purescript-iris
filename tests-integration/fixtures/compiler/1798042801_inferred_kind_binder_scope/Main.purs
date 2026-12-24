module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

foreign import data Undetermined :: forall k (a :: k) (b :: k). Proxy a

data Recursive :: forall k (a :: k). Proxy (Undetermined :: Proxy a) -> Type
data Recursive p = End | Recursive (Recursive p)

data Late :: Type -> forall k (a :: k). Proxy (Undetermined :: Proxy a) -> Type
data Late t p = LateEnd | Late (Late t p)

data Reference :: forall k (a :: k). Proxy (Undetermined :: Proxy a) -> Type
data Reference p = Reference (Recursive p)

class Class :: forall k (a :: k). Proxy (Undetermined :: Proxy a) -> Constraint
class Class p where
  member :: Class p => Recursive p
