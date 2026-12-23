module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

foreign import data Arrow :: Proxy Function
foreign import data Solve :: forall (f :: Type -> Type -> Type). Proxy f -> f Type Type

infixr 5 type Solve as %

type Prefix = Solve Arrow Int
type Operator = Arrow % Int
