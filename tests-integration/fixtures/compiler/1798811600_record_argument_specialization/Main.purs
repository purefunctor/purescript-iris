module Main where

import Prelude

import Lib (config, iterate, opaque, plus, shared, twice)

count :: Int
count = config.nested.count - opaque.nested.count

strict :: Int
strict = shared.nested.count

token :: Int -> { index :: Int }
token _ = shared.token

split :: (Int -> Int) -> Int
split read = twice { q: let pair = { x: read 1, y: read 2 } in pair.x - pair.y }

run :: Int -> Int
run = iterate (\x -> x + 1) { seed: plus 1 2 }
