module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data Box a = Box a

data W (v :: forall (b :: Type). Proxy b -> Grow (Box b)) = W

type Grow a = Tagged W a

data Tagged :: forall k. k -> Type -> Type
data Tagged a b = Tagged

class C a

instance C (Grow Int)
