module Main where

import Prelude

import Data.Array as Array
import Effect (Effect)
import Effect.Console (logShow)
import Effect.Ref as Ref

type Operations = { step :: Int -> Int, again :: Int -> Int -> Int }

loop :: Int -> Int -> Int
loop increment count = go count 0
  where
  operations :: Operations
  operations = { step: \value -> value + increment, again: \rounds total -> go rounds total }

  go rounds total =
    if rounds == 0 then total
    else operations.again (rounds - 1) (operations.step total + Array.length [ operations ])

main :: Effect Unit
main = do
  increment <- Ref.new 2 >>= Ref.read
  logShow (loop increment 1000)
