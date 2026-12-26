module Main where

import Prelude

import Data.Array as Array
import Data.Either (Either(..))
import Data.Function.Uncurried (Fn0, mkFn0, runFn0)
import Effect (Effect)
import Effect.Console (log)
import Effect.Exception (message, try)
import Effect.Exception.Unsafe (unsafeThrow)
import Effect.Ref as Ref

main :: Effect Unit
main = do
  let
    values = Array.range 1 3
    fail :: Fn0 String
    fail = mkFn0 \_ -> unsafeThrow (show values)
  ref <- Ref.new fail
  let attempt = do
        result <- try do
          fn <- Ref.read ref
          log (runFn0 fn)
        case result of
          Left error -> log (message error)
          Right _ -> pure unit
  attempt
  attempt
