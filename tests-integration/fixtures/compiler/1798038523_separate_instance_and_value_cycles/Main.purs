module Main where

class Walk a where
  walk :: a -> Int

data First = First

instance Walk First where
  walk = stepFirst

stepFirst :: First -> Int
stepFirst = walk

data Second = Second

instance Walk Second where
  walk = stepSecond

stepSecond :: Second -> Int
stepSecond = walk
