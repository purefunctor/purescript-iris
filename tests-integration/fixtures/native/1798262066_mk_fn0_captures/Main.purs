module Main where

import Prelude

import Data.Array as Array
import Data.Function.Uncurried (mkFn0, runFn0)
import Effect (Effect)
import Effect.Console (logShow)
import Effect.Ref as Ref

main :: Effect Unit
main = do
  let append xs i = runFn0 (mkFn0 \_ -> Array.snoc xs i)
  let values = Array.foldl append [] (Array.range 1 32)
  ref <- Ref.new (mkFn0 \_ -> Array.snoc values 33)
  saved <- Ref.read ref
  logShow (Array.takeEnd 3 (runFn0 saved))
  logShow (Array.takeEnd 3 (runFn0 saved))
  logShow (Array.takeEnd 3 values)
