module Main where

class Offset where
  offset :: Int

instance Offset where
  offset = 10

data Box a = Box a

map :: forall a b. (Offset => a -> b) -> Box a -> Box b
map function (Box value) = Box (function value)

pair :: Int -> Int -> Array Int
pair left right = [left, right]

applied :: Box (Array Int)
applied = ado
  value <- Box 1
  in pair value offset
