module Main where

data Item = Item

class Size a where
  size :: a -> Int

instance Size Item where
  size :: Size Item => Item -> Int
  size = \_ -> 1

result :: Int
result = size Item
