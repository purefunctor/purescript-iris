module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data Box a = Box a

foreign import data Value :: forall (a :: Type). Proxy a -> Grow (Box a)
foreign import data Index :: forall (a :: Type). Proxy a

type KindOf :: forall k. k -> Type
type KindOf (a :: k) = k

type Grow :: Type -> Type
type Grow a = KindOf (Value (Index :: Proxy a))

type Wrapped = Grow Int

class Class a

instance Class (Box Wrapped)
