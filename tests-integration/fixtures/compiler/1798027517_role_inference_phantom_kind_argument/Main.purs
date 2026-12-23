module Main where

import Safe.Coerce (coerce)

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

data Kind k = Kind (forall (a :: k). Proxy a)

newtype Age = Age Int

accepted :: Kind Int -> Kind Age
accepted = coerce
