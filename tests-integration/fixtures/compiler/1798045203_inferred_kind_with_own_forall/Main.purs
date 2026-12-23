module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

foreign import data Any :: forall k (a :: k) (b :: k). Proxy a

foreign import data Unused :: forall (u :: Type). Type

type Both :: Type -> Type -> Type
type Both x a = a -> forall k. k -> a

foreign import data Pick :: forall (f :: Both Unused Type). Type

data Data :: Both Unused (Proxy Pick -> Type)
data Data p i q = End | Data (Data p i q)

data UseData p q = UseData (Data p Int q)
