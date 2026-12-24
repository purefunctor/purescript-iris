module Main where

import Safe.Coerce (coerce)

data K1

data K2

data Key :: forall k. k -> Type
data Key a = Key Int

type role Key nominal

data Holder k = Holder (forall (a :: k). Key a)

holder :: Holder K1 -> Holder K2
holder = coerce
