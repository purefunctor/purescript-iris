module Main where

import Safe.Coerce (coerce)

data K1

data K2

foreign import data Indexed :: forall k. k -> Type

data Explicit k = Explicit (forall (a :: k). Indexed a)

data SameKind :: forall k. k -> k -> Type
data SameKind a b = SameKind

data Inferred a = Inferred (forall b. SameKind a b -> Indexed b)

explicit :: Explicit K1 -> Explicit K2
explicit = coerce

inferred :: Inferred Int -> Inferred Array
inferred = coerce

sameKind :: Inferred Int -> Inferred String
sameKind = coerce
