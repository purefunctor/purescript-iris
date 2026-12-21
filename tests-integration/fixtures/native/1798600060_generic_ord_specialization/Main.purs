module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

fibonacci :: forall a. Ord a => Ring a => a -> a
fibonacci n = if n < one + one then n else fibonacci (n - one) + fibonacci (n - (one + one))

largest :: forall a. Ord a => a -> a -> a -> a
largest a b c = max a (max b c)

main :: Effect Unit
main = do
  log (show (fibonacci 25))
  log (show (largest 3 9 4))
  log (show (compare 2 1))
