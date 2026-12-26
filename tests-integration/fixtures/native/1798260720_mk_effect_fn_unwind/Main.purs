module Main where

import Prelude

import Data.Array as Array
import Data.Either (Either(..))
import Effect (Effect)
import Effect.Console (logShow)
import Effect.Exception (message, try)
import Effect.Exception.Unsafe (unsafeThrow)
import Effect.Uncurried (mkEffectFn3, runEffectFn3)

combine :: Array Int -> Array Int -> Array Int -> Effect (Array Int)
combine left right =
  if Array.length left == Array.length right then unsafeThrow (show right)
  else \rest -> pure (left <> right <> rest)

main :: Effect Unit
main = do
  let values = Array.range 1 3
  let append = runEffectFn3 (mkEffectFn3 combine) values
  result <- try (append values (Array.range 4 5))
  case result of
    Left error -> logShow (message error)
    Right array -> logShow array
  logShow =<< append [ 4 ] [ 5, 6 ]
  logShow values
