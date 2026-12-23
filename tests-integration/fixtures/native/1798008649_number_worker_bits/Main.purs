module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

foreign import sample :: Int -> Number
foreign import inspect :: Number -> String

readSample :: Int -> Int -> Number
readSample 0 index = sample index
readSample depth index = readSample (depth - 1) index

main :: Effect Unit
main = do
  log (inspect (readSample 2 0))
  log (inspect (readSample 2 1))
  log (inspect (readSample 2 2))
  log (inspect (readSample 2 3))
