module Main where

import Prelude

import Data.Array as Array
import Data.Maybe (fromMaybe)
import Effect (Effect)
import Effect.Console (logShow)
import Effect.Ref as Ref

type Counter = { step :: Int -> Int, limit :: Int }

counter :: Array Int -> Int -> Counter
counter table seed = self
  where
  self =
    { step: \value -> if value >= self.limit then value + fromMaybe 0 (Array.index table value) else self.step (value + 1)
    , limit: fromMaybe 0 (Array.head (map (\value -> if value < 0 then self.limit else value) [ seed ]))
    }

loop :: Int -> Int -> Int -> Int
loop size count total =
  if count == 0 then total
  else loop size (count - 1) ((total + (counter (Array.range count (count + size)) (count `mod` 7)).step 0) `mod` 100003)

main :: Effect Unit
main = do
  rounds <- Ref.new 200 >>= Ref.read
  size <- Ref.new 10000 >>= Ref.read
  logShow (loop size rounds 0)
