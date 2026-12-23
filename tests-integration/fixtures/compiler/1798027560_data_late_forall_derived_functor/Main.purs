module Main where

import Prelude

data Pair :: Type -> forall k. (k -> Type) -> k -> Type
data Pair a f b = Pair a (f b)

derive instance Functor f => Functor (Pair a f)
