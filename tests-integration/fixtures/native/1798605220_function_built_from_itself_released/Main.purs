module Main where

import Prelude

import Data.Array as Array
import Effect (Effect)
import Effect.Console (logShow)
import Effect.Ref as Ref

prepare :: Int -> (Int -> Int) -> Int -> Int
prepare size next = \n -> if n <= 0 then total else next (n - 1)
  where
  total = Array.length (Array.range 1 size)

descend :: Int -> Int
descend size = go size
  where
  go = prepare size \n -> go n

main :: Effect Unit
main = do
  size <- Ref.new 4 >>= Ref.read
  logShow (descend size)
