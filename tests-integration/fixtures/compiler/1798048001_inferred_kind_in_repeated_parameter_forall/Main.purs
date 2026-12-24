module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

foreign import data Any :: forall k (a :: k) (b :: k). Proxy a

foreign import data Unused :: forall (u :: Type). Type

type Repeat :: Type -> Type -> Type
type Repeat x a = a -> a -> Type

data Data :: Repeat Unused (forall k (a :: k). Proxy (Any :: Proxy a) -> Type) -> Type
data Data p = End | Data (Data p)

data Late :: Repeat Unused (forall k (a :: k). Proxy (Any :: Proxy a) -> Type) -> forall k (a :: k). Proxy (Any :: Proxy a) -> Type
data Late p q = LateEnd | Late (Late p q)

class Class :: Repeat Unused (forall k (a :: k). Proxy (Any :: Proxy a) -> Type) -> Constraint
class Class p where
  member :: Class p => Int
