module Main where

import Prelude

class Next a b | a -> b where
  next :: a -> b

instance Next Int Boolean where
  next value = value > 3

instance Next Boolean String where
  next value = if value then "yes" else "no"

same :: forall a. a -> a -> a
same value _ = value

step count = first count (same count count)

first count value = second count (next value)

second count value = third count (next value)

third count value = if count == 0 then show value else step (count - 1)
