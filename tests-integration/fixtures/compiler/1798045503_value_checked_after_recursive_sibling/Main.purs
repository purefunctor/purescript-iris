module Main where

import Prelude

gamma :: Int -> Int
gamma =
  let
    loop n = if n > 2 then n else loop (n + 1)
    next = const delta (loop 0)
  in
    next

delta :: Int -> Int
delta = \n -> if n > 3 then n else gamma (n + 1)
