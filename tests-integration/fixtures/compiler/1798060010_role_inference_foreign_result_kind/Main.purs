module Main where

import Safe.Coerce (coerce)

data K1

data K2

foreign import data Any :: forall k. k

foreign import data Result :: forall k. Type -> k

data HoldsAny k = HoldsAny (forall (a :: k). Any a)

data HoldsResult k = HoldsResult (forall (a :: k). Result Int a)

holdsAny :: HoldsAny K1 -> HoldsAny K2
holdsAny = coerce

holdsResult :: HoldsResult K1 -> HoldsResult K2
holdsResult = coerce
