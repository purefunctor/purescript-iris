module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

data Loop = Loop (Loop -> Int -> String -> Int)

go :: Loop -> Int -> String -> Int
go self n label = if n == 0 then (if label == "" then 0 else 1) else step self (n - 1) (show n)

step :: Loop -> Int -> String -> Int
step self n label = case self of
  Loop f -> f self n label

main :: Effect Unit
main = log (show (go (Loop go) 3000 "start"))
