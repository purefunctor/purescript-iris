module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

sign :: Number -> String
sign x = if 1.0 / x < 0.0 then "negative" else "positive"

main :: Effect Unit
main = do
  log (sign (-0.0))
  log (sign 0.0)
