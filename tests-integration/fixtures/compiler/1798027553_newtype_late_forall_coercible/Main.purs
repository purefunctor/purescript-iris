module Main where

import Safe.Coerce (coerce)

newtype Tagged :: Type -> forall k. k -> Type
newtype Tagged a b = Tagged a

wrap :: Int -> Tagged Int "label"
wrap = coerce

unwrap :: Tagged Int "label" -> Int
unwrap = coerce
