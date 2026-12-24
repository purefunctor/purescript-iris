module Main where

class Offset where
  offset :: Int

instance Offset where
  offset = 10

data Box a = Box Int a

map :: forall a b. (a -> b) -> Box a -> Offset => Box b
map function (Box _ value) = Box offset (function value)

apply :: forall a b. Box (a -> b) -> Box a -> Offset => Box b
apply (Box count function) (Box _ value) = Box count (function value)

applied :: Box (Array Int)
applied = ado
  first <- Box 0 1
  second <- Box 0 2
  third <- Box 0 3
  in [first, second, third]
