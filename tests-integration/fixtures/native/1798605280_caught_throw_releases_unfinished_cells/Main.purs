module Main where

import Prelude

import Data.Array as Array
import Data.Either (Either(..))
import Data.Maybe (fromMaybe)
import Effect (Effect)
import Effect.Console (log, logShow)
import Effect.Exception (message, throw, try)
import Effect.Ref as Ref
import Effect.Unsafe (unsafePerformEffect)

type Counter = { step :: Int -> Int, limit :: Int }

counter :: Int -> Counter
counter seed = self
  where
  self =
    { step: \value -> if value >= self.limit then value else self.step (value + 1)
    , limit: fromMaybe 0 (Array.head (let values = [ seed ] in map check values))
    }

  check value
    | value < 0 = unsafePerformEffect (throw "negative")
    | value > 100 = self.limit
    | otherwise = value

attempt :: Int -> Effect Unit
attempt value = do
  source <- Ref.new value
  result <- try do
    seed <- Ref.read source
    pure ((counter seed).step 0)
  case result of
    Left error -> log (message error)
    Right total -> logShow total

main :: Effect Unit
main = do
  attempt 3
  attempt (-1)
  attempt 5
