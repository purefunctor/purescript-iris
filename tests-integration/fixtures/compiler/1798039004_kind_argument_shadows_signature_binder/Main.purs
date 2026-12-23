module Main where

type K r = forall k. k -> r

type Ignore :: forall ignored. ignored -> Type -> Type
type Ignore a b = b

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data Shadowed :: K (Ignore Proxy (K Type) -> Type)
data Shadowed a f = Shadowed (Proxy a) (Proxy (f 1)) (Proxy (f "x"))

shadowed :: Shadowed Int Proxy
shadowed = Shadowed Proxy Proxy Proxy
