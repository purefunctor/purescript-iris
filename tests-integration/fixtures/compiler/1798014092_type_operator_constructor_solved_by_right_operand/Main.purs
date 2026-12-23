module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

foreign import data Solve :: forall (f :: Type -> Type -> Type). Proxy f -> f Type Type
foreign import data Same :: Proxy Function -> Type

infixr 5 type Solve as %

type Operator p = p % Same p
