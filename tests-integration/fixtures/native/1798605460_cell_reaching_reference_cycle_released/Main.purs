module Main where

import Prelude

import Data.Array as Array
import Data.Maybe (fromMaybe)
import Effect (Effect)
import Effect.Console (logShow)
import Effect.Ref as Ref
import Effect.Unsafe (unsafePerformEffect)

type Counter = { step :: Int -> Int, limit :: Int }

counter :: Ref.Ref (Array Counter) -> Int -> Counter
counter reference seed = self
  where
  self =
    { step: \value ->
        if value >= self.limit then value + Array.length (unsafePerformEffect (Ref.read reference))
        else self.step (value + 1)
    , limit: fromMaybe 0 (Array.head (map (\value -> if value < 0 then self.limit else value) [ seed ]))
    }

main :: Effect Unit
main = do
  seed <- Ref.new 3 >>= Ref.read
  reference <- Ref.new []
  let made = counter reference seed
  Ref.write [ made ] reference
  logShow (made.step 0)
