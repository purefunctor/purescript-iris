module Lib where

import Prelude

twice :: { q :: Int } -> Int
twice row = row.q + row.q

plus :: forall a. Semiring a => a -> a -> a
plus a b = add a b

iterate :: (Int -> Int) -> { seed :: Int } -> Int -> Int
iterate step config = go config.seed
  where
  go acc n =
    if n == 0 then acc
    else go (step acc + acc * 2 + acc * 3 + acc * 4 + acc * 5) (n - 1)
