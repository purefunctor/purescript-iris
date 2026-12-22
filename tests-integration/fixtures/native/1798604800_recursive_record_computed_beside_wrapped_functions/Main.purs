module Main where

import Prelude

import Effect (Effect)
import Effect.Console (logShow)
import Effect.Ref as Ref

above :: Int -> (Int -> Int) -> Int -> Int
above limit handler = \value -> if value > limit then handler value else value

make :: Int -> { limit :: Int, run :: Int -> Int, first :: Int -> Int, second :: Int -> Int }
make seed = self
  where
  self =
    { limit: seed * 2
    , run: \value -> if value >= self.limit then value else next value
    , first: above 1 (above 2 (\value -> value + seed))
    , second: above 3 (above 4 (\value -> value + seed))
    }
  next value = self.run (value + 1)

main :: Effect Unit
main = do
  seed <- Ref.new 2 >>= Ref.read
  let result = make seed
  logShow (result.run 0)
  logShow (result.first 2)
  logShow (result.second 9)
