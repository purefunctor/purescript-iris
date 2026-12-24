module Main where

import Safe.Coerce (coerce)

foreign import data Indexed :: forall k. k -> Type

data SameKind :: forall k. k -> k -> Type
data SameKind a b = SameKind

data First a = First (Second a)

data Second a = Second (Fields a)

type Fields a = { first :: First a, indexed :: forall b. SameKind a b -> Indexed b }

invalid :: First Int -> First Array
invalid = coerce

sameKind :: First Int -> First String
sameKind = coerce
