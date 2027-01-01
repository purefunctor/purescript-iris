module Main where

import Prelude

import Lib (iterate, plus, twice)

split :: (Int -> Int) -> Int
split read = twice { q: let pair = { x: read 1, y: read 2 } in pair.x - pair.y }

run :: Int -> Int
run = iterate (\x -> x + 1) { seed: plus 1 2 }
