module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

foreign import data W :: forall k (a :: k). Proxy a
foreign import data Q :: forall k. Type -> k -> Type
foreign import data AnyQ :: forall k (p :: Type) (a :: k) (b :: Q p a). Q p a

data D :: forall (p :: Type) (f :: forall k (a :: k). Proxy (AnyQ :: Q p a) -> Type). f W -> Type
data D x = End

data M x = M (D x)
