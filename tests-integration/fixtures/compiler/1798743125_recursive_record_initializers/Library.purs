module Library where

import Prelude

type Counter = { start :: Int, step :: Int -> Int }

counter :: Int -> Counter
counter limit = loop
  where
  loop = { start: 1, step: \n -> if n >= limit then n else loop.step (n + 1) }

newtype Knot = Knot { self :: Knot, value :: Int }

knot :: Int -> Knot
knot value = loop
  where
  loop = Knot { self: loop, value }
