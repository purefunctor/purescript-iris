module Main where

import Safe.Coerce (coerce)

data K1

data K2

newtype Age = Age Int

data Key :: forall k. k -> Type
data Key a = Key Int

type role Key representational

data Holder k = Holder (forall (a :: k). Key a)

newtype Pair :: forall j k. j -> k -> Type
newtype Pair a b = Pair Int

type role Pair representational phantom

data First j = First (forall (a :: j) (b :: K1). Pair a b)

data Second k = Second (forall (a :: K1) (b :: k). Pair a b)

data Apply f a = Apply (f a)

data Inferred k = Inferred (forall (f :: k -> Type) (a :: k). Apply f a -> f a)

holder :: Holder K1 -> Holder K2
holder = coerce

sameKind :: Key Int -> Key Age
sameKind = coerce

first :: First K1 -> First K2
first = coerce

second :: Second K1 -> Second K2
second = coerce

inferred :: Inferred K1 -> Inferred K2
inferred = coerce
