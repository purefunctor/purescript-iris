module Main where

import Prelude

class Step a where
  advance :: a -> Int -> a

instance stepInt :: Step Int where
  advance start = go start
    where
    go value 0 = value
    go value n = go (value + 3) (n - 1)

advanceInt :: Int -> Int -> Int
advanceInt = advance
