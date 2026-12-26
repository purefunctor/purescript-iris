module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

data Pair = Pair Int Int

make :: Int -> Pair
make n = Pair n (n + 2)

difference :: Pair -> Int
difference (Pair first second) = first - second

main :: Effect Unit
main = do
  case make 3 of
    Pair first second -> log (show (first + second))
  log (show (difference (make 7)))
