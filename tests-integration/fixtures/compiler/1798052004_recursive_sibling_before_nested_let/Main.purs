module Main where

import Prelude

total :: Int
total =
  let
    zero = \n -> if n <= 0 then 1 else zero (n - 1)
    outer =
      let
        one = delayed 1
        loopOne = \n -> if n <= 0 then one else loopOne (n - 1)
        two = step 1
        walkTwo = \n -> if n <= 0 then two else walkTwo (n - 1)
      in
        loopOne 1 + walkTwo 1
    delayed = \n -> if n <= 0 then outer else n
  in
    outer

step :: Int -> Int
step = \n -> if n <= 0 then total else n
