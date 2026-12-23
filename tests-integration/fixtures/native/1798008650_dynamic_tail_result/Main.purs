module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)
import Effect.Ref as Ref

first :: Int -> (Int -> Int) -> Int
first 0 _ = 17
first n f = second (n - 1) f

second :: Int -> (Int -> Int) -> Int
second 0 f = f 3
second n f = first (n - 1) f

main :: Effect Unit
main = do
  cell <- Ref.new (_ + 4)
  f <- Ref.read cell
  log (show (first 1000000 f))
  log (show (first 1000001 f))
