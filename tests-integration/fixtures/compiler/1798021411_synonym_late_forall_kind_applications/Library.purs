module Library where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

type Ignore :: Type -> forall k. k -> Type
type Ignore a = Proxy

infixr 5 type Ignore as <+
