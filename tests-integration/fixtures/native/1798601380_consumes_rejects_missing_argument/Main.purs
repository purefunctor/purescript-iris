module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

foreign import describe :: String -> String

main :: Effect Unit
main = log (describe "value")
