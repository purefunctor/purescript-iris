module Main where

import Iris.Effect (Services)

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data Database = Database

foreign import data Arrow :: Proxy Function
foreign import data Serve :: forall (f :: Type -> Type -> Type). Proxy f -> f Services Type

infixr 5 type Serve as %

type Prefix = Serve Arrow Database
type Operator = Arrow % Database
