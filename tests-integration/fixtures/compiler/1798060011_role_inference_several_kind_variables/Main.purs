module Main where

import Safe.Coerce (coerce)

foreign import data Indexed :: forall k. k -> Type

data SameKind :: forall k. k -> k -> Type
data SameKind a b = SameKind

data Prefix :: forall j k. j -> k -> Type
data Prefix a b = Prefix (forall c. SameKind b c -> Indexed c)

data Late :: forall j. j -> forall k. k -> Type
data Late a b = Late (forall c. SameKind b c -> Indexed c)

prefixFirst :: Prefix Int Int -> Prefix Array Int
prefixFirst = coerce

prefixSecond :: Prefix Int Int -> Prefix Int Array
prefixSecond = coerce

lateFirst :: Late Int Int -> Late Array Int
lateFirst = coerce

lateSecond :: Late Int Int -> Late Int Array
lateSecond = coerce
