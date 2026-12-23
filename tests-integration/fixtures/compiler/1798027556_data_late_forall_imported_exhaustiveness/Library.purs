module Library where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data Tagged :: Type -> forall k. k -> Type
data Tagged a b = Tagged a (Proxy b) | Untagged
