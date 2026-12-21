module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

isEven :: Int -> Boolean
isEven 0 = true
isEven n = isOdd (n - 1)

isOdd :: Int -> Boolean
isOdd 0 = false
isOdd n = isEven (n - 1)

countdown :: Int -> Effect Unit
countdown 0 = log "done"
countdown n = countdown (n - 1)

main :: Effect Unit
main = do
  log (show (isEven 1000000))
  log (show (isOdd 1000001))
  countdown 1000000
