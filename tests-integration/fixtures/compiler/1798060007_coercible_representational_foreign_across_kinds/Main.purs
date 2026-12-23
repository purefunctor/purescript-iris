module Main where

import Safe.Coerce (coerce)

data K1

data K2

newtype Age = Age Int

foreign import data Exists :: forall k. (k -> Type) -> Type

type role Exists representational

data Holder k = Holder (forall (f :: k -> Type). Exists f -> Int)

data Same a k = Same a (forall (f :: k -> Type). Exists f -> Int)

holder :: Holder K1 -> Holder K2
holder = coerce

sameKind :: Same Int K1 -> Same Age K1
sameKind = coerce
