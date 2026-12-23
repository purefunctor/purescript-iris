module Main where

import Prelude

import Data.Array as Array
import Data.Maybe (fromMaybe)
import Effect (Effect)
import Effect.Console (logShow)
import Effect.Ref as Ref
import Foreign.Object as Object

type Counter = { step :: Int -> Int, limit :: Int }

holder :: Object.Object Counter -> Int -> Counter
holder table seed = self
  where
  self =
    { step: \value -> if value >= self.limit then value + Object.size table else self.step (value + 1)
    , limit: fromMaybe 0 (Array.head (map (\value -> if value < 0 then self.limit else value) [ seed ]))
    }

main :: Effect Unit
main = do
  seed <- Ref.new 3 >>= Ref.read
  logShow ((holder (Object.singleton "inner" (holder Object.empty seed)) seed).step 0)
