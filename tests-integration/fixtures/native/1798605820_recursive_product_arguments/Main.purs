module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

data Acc = Acc Int Int

loop :: Acc -> Int
loop (Acc 0 total) = total
loop (Acc n total) = loop (Acc (n - 1) (total + n))

start :: Int -> Acc
start n = Acc n 7

main :: Effect Unit
main = do
  log (show (loop (Acc 10000 7)))
  log (show (loop (start 3)))
