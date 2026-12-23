module Main where

import Safe.Coerce (coerce)

newtype A x a = A (B x a)
newtype B x a = B (A x a)

newtype Age = Age Int

convert :: A String Int -> A String Age
convert = coerce
