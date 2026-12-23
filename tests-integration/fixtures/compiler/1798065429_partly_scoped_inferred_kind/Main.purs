module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

foreign import data Q :: forall k. Type -> k -> Type

foreign import data Any :: forall k (p :: Type) (a :: k) (b :: Q p a). Q p a

data D :: forall (p :: Type). Proxy (Proxy :: forall k (a :: k). Proxy (Any :: Q p a) -> Type) -> Type
data D x = End | D (D x)

newtype N :: forall (p :: Type). Proxy (Proxy :: forall k (a :: k). Proxy (Any :: Q p a) -> Type) -> Type
newtype N x = N (Proxy (N x))
