-- @inline Data.Show.showIntImpl never
module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

data Result = Empty | Found String String

lookup :: Int -> Result
lookup n = Found ("key " <> show n) ("value " <> show (n + 1))

main :: Effect Unit
main = case lookup 4 of
  Found _ value -> log value
  _ -> log "missing"
