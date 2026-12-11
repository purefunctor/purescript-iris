module Main where

topLevel :: Int
topLevel = 1
topLevel = 2

localWhere :: Int
localWhere = y
  where
  y = 1
  y = 2

class Value a where
  value :: a

instance Value Int where
  value = 1
  value = 2
