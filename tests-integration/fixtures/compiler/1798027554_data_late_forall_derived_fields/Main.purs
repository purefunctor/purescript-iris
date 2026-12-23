module Main where

import Prelude

import Data.Generic.Rep (class Generic)

data Tagged :: Type -> forall k. k -> Type
data Tagged a b = Tagged a

derive instance Eq a => Eq (Tagged a b)
derive instance Generic (Tagged a b) _
