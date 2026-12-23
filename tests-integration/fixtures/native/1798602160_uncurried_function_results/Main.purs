module Main where

import Prelude

import Data.Function.Uncurried (Fn2, runFn2)
import Effect (Effect)
import Effect.Console (log)
import Effect.Uncurried (EffectFn1, runEffectFn1)

foreign import makeScaler :: EffectFn1 Int (Int -> Int)

foreign import makeOffset :: Fn2 Int Int (Int -> Int)

main :: Effect Unit
main = do
  scale <- runEffectFn1 makeScaler 3
  log (show (scale 5))
  log (show (runFn2 makeOffset 10 20 7))
