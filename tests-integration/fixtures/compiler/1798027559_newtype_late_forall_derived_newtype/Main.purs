module Main where

import Data.Newtype (class Newtype)

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

newtype Wrapped :: Type -> forall k. k -> Type
newtype Wrapped a b = Wrapped (Proxy b)

derive instance Newtype (Wrapped a b) _
