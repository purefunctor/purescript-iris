module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

data Box = Box (Int -> Int -> Int -> Int)

combine :: Int -> Int -> Int -> Int
combine a b c = a + b * c

run :: Box -> Int -> Int -> Int
run box n total = case box of
  Box f -> if n == 0 then total else run box (n - 1) (f total n 2)

main :: Effect Unit
main = log (show (run (Box combine) 5000 0))
