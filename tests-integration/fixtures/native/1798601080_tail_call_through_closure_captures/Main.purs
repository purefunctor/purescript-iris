-- @inline export next never
-- @inline Data.Show.showIntImpl never
module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

data Box = Box (Int -> Int)

next :: Box -> Int -> Int
next (Box f) n = f n

countDown :: String -> Int -> Int
countDown label n =
  if n == 0 then (if label == "" then 1 else 0)
  else next (Box (countDown label)) (n - 1)

main :: Effect Unit
main = do
  log (show (countDown "unique" 3000))
  let label = "shared" <> show 1
  let shared = Box (countDown label)
  log (show (next shared 3000 + next shared 10))
