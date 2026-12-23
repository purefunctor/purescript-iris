module Main where

class Offset where
  offset :: Int

instance Offset where
  offset = 10

bind :: Int -> (Int -> Offset => Int) -> Int
bind value next = next value

result :: Int
result = do
  first <- 1
  second <- 2
  first
