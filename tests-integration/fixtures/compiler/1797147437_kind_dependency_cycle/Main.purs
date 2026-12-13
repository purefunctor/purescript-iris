module Main where

data Proxy (a :: Type) = Proxy

dependent :: forall k (f :: k -> Type) (a :: k). Proxy k -> Proxy (f a) -> Proxy k
dependent x _ = x

independent :: forall k (f :: Type -> Type) (a :: Type). Proxy k -> Proxy (f a) -> Proxy k
independent x _ = x

type Ignore (k :: Type) = Type

erased :: forall k (f :: Ignore k -> Type) (a :: Ignore k). Proxy k -> Proxy (f a) -> Proxy k
erased x _ = x

cycle x = dependent x x
valid x = independent x x
ignored x = erased x x
