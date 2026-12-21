module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)
import Other (otherName)

foreign import mainName :: Int

main :: Effect Unit
main = do
  log (show mainName)
  log (show otherName)
