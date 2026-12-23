module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

foreign import data Any :: forall k (a :: k) (b :: k). Proxy a

foreign import data Unused :: forall (u :: Type). Type

type Dependent :: Type -> Type -> Type
type Dependent x a = forall (p :: a). Proxy p -> Type

data Data :: Dependent Unused (forall k (a :: k). Proxy (Any :: Proxy a) -> Type)
data Data x = End | Data (Data x)
