module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

foreign import scale :: Int -> String -> String

main :: Effect Unit
main = log (scale 2 "a")
