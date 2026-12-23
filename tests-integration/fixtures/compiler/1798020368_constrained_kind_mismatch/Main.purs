module Main where

import Prelude

data Box :: (Type -> Type) -> Type
data Box f = Box

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data Constrained :: Show Int => Type -> Type
data Constrained a = Constrained

mismatched :: Box Constrained
mismatched = Box

polymorphic :: Proxy Constrained
polymorphic = Proxy
