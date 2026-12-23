module Main where

import Prelude

import Data.Array as Array
import Data.Maybe (fromMaybe)
import Effect (Effect)
import Effect.Console (logShow)
import Effect.Ref as Ref

type Counter = { step :: Int -> Int, limit :: Int }

counter :: Int -> Counter
counter seed = self
  where
  self =
    { step: \value -> if value >= self.limit then value else self.step (value + 1)
    , limit: fromMaybe 0 (Array.head (map (\value -> if value < 0 then self.limit else value) [ seed ]))
    }

loop :: Counter -> Int -> Int -> Int
loop kept count total =
  if count == 0 then total
  else loop kept (count - 1) ((total + (counter (count `mod` 7)).step 0 + kept.step 0) `mod` 100003)

main :: Effect Unit
main = do
  rounds <- Ref.new 3000 >>= Ref.read
  logShow (loop (counter 3) rounds 0)
