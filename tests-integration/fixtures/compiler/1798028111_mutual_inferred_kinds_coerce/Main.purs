module Main where

import Safe.Coerce (coerce)

data A x a = A (B x a) | Stop a
newtype B x a = B (A x a)

newtype Age = Age Int

unwrap :: forall x a. B x a -> A x a
unwrap = coerce

age :: B Array Int -> A Array Age
age = coerce

invalid :: B Array Int -> A Array String
invalid = coerce
