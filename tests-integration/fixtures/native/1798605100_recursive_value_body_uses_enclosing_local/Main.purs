module Main where

import Prelude

import Effect (Effect)
import Effect.Console (logShow)
import Effect.Ref as Ref

total :: Int -> Int -> ((Int -> Int) -> Int -> Int) -> Int
total seed start choose = result
  where
  result =
    let
      half = seed / 2
    in
      choose (\value -> if value > 100 then result else value + half * half) start

main :: Effect Unit
main = do
  seed <- Ref.new 6 >>= Ref.read
  choose <- Ref.new (\next value -> next (next value)) >>= Ref.read
  logShow (total seed 1 choose)
