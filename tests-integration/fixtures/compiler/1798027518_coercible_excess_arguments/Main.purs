module Main where

import Safe.Coerce (coerce)

foreign import data Id :: forall k. k -> k

newtype Age = Age Int

rejected :: Id Array Int -> Id Array Age
rejected = coerce
