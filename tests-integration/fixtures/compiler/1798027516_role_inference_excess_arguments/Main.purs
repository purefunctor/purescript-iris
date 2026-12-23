module Main where

import Safe.Coerce (coerce)

foreign import data Id :: forall k. k -> k

data Excess a = Excess (Id Array a)

newtype Age = Age Int

rejected :: Excess Int -> Excess Age
rejected = coerce
