module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

data Box = Box Int

loop :: Int -> Box -> Box -> Int
loop n (Box x) (Box y) =
  if n == 0 then 10 * x + y
  else loop (n - 1) (Box y) (Box (x + 1))

main :: Effect Unit
main = log (show (loop 2 (Box 2) (Box 7)))
