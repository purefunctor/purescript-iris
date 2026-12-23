module Main where

import Prelude

total :: Int
total =
  let
    start = step 0
    loop n = if n == 0 then start else loop (n - 1)
  in
    loop 3

step :: Int -> Int
step = \n -> if n == 0 then total else n

indirectTotal :: Int
indirectTotal =
  let
    start = indirectStep 0
    middle = start
    loop n = if n == 0 then middle else loop (n - 1)
  in
    loop 3

indirectStep :: Int -> Int
indirectStep = \n -> if n == 0 then indirectTotal else n
