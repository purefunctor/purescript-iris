module Main where

import Prelude

import Effect (Effect)
import Effect.Console (logShow)
import Effect.Ref as Ref

type Counter = { step :: Int -> Int, stop :: Int -> Boolean }

make :: Int -> (Counter -> Int) -> { size :: Int, later :: Int -> Int }
make seed use = { size: use self, later: \value -> go value }
  where
  self =
    { step: \value -> if value > 5 then go value else value + seed
    , stop: \value -> value > 100
    }

  go value = if self.stop value then value else go (value + 1)

main :: Effect Unit
main = do
  seed <- Ref.new 2 >>= Ref.read
  use <- Ref.new (\counter -> counter.step 1) >>= Ref.read
  let result = make seed use
  logShow result.size
  logShow (result.later 3)
