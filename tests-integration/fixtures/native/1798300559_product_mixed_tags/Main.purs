-- @inline Data.Show.showIntImpl never
module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

data Direction = Forward Int Int | Backward Int Int

choose :: Int -> Direction
choose n = if n < 0 then Backward n (n - 1) else Forward n (n + 1)

describe :: Int -> String
describe n = case choose n of
  Forward start end -> show start <> " to " <> show end
  _ -> "backward"

main :: Effect Unit
main = do
  log (describe 3)
  log (describe (-2))
