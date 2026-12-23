module Main where

import Prelude

import Data.Array as Array
import Data.Maybe (fromMaybe)
import Effect (Effect)
import Effect.Console (logShow)
import Effect.Ref as Ref
import Effect.Unsafe (unsafePerformEffect)

type Counter = { step :: Int -> Int, limit :: Int }

counter :: Int -> Counter
counter seed = self
  where
  self =
    { step: \value -> if value >= self.limit then value else self.step (value + 1)
    , limit: fromMaybe 0 (Array.head (map (\value -> if value < 0 then self.limit else value) [ seed ]))
    }

seedValue :: Int
seedValue = unsafePerformEffect (Ref.new 4 >>= Ref.read)

kept :: Counter
kept = counter seedValue

table :: Array Counter
table = map counter (Array.range 1 seedValue)

loop :: Int -> Int -> Int
loop count total =
  if count == 0 then total
  else loop (count - 1) ((total + (counter (count `mod` 7)).step 0 + kept.step 0 + Array.foldl (\sum item -> sum + item.step 0) 0 table) `mod` 100003)

main :: Effect Unit
main = do
  rounds <- Ref.new 700 >>= Ref.read
  logShow (loop rounds 0)
  logShow (kept.step 1)
