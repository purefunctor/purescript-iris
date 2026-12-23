module Main where

class Walk a where
  walk :: a -> Int

instance Walk Int where
  walk = size

limit :: Int
limit = 1

size :: Int -> Int
size
  | 1 <- limit = \_ -> 1
  | true = walk
