module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

type Adder = Int -> Int -> Int

foreign import addSynonym :: Adder

foreign import showWith :: forall a. Show a => a -> String

main :: Effect Unit
main = do
  log (show (addSynonym 2 3))
  log (showWith 7)
