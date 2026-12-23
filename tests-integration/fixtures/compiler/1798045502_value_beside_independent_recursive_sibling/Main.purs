module Main where

import Prelude

gamma :: Int -> Int
gamma =
  let
    advance = delta
    even = \n -> odd n
    odd = \n -> if n > 100 then n else even (n + 1)
  in
    advance

delta :: Int -> Int
delta = \n -> if n > 3 then n else gamma (n + 1)
