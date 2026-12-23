module Main where

import Prelude

import Effect (Effect)
import Effect.Console (logShow)

foreign import extended :: Int -> Int

main :: Effect Unit
main = logShow (extended 20)
