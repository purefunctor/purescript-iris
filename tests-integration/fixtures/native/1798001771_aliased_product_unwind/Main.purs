module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)
import Effect.Exception (catchException, message, throw)
import Effect.Ref as Ref

data Pair = Pair String String

duplicate :: Int -> Pair
duplicate n =
  let text = "value " <> show n
  in Pair text text

main :: Effect Unit
main = catchException (\error -> log (message error)) do
  source <- Ref.new 7
  n <- Ref.read source
  case duplicate n of
    Pair first second -> do
      if n == 7 then throw first else pure unit
      log second
