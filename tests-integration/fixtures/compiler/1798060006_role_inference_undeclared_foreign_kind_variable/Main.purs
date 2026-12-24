module Main where

import Safe.Coerce (coerce)

data K1

data K2

foreign import data Harmless :: forall k. k -> Type

data Holder k = Holder (forall (a :: k). Harmless a -> Int)

holder :: Holder K1 -> Holder K2
holder = coerce
