module Main where

import Counter.Local (double, increment)

step :: Int -> Int
step n = increment (double n)
