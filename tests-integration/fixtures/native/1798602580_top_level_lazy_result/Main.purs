module Main where

import Prelude

import Data.Array as Array
import Data.Lazy (Lazy, defer, force)
import Effect (Effect)
import Effect.Console (log)

expensive :: Lazy (Array Int)
expensive = defer \_ -> Array.range 1 100

main :: Effect Unit
main = do
  log (show (Array.length (force expensive)))
  log (show (Array.take 3 (force expensive)))
