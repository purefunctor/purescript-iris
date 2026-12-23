module Main where

class Combine a where
  empty :: a
  combine :: a -> a -> a

instance Combine Int where
  empty = 0
  combine a _ = a

data Box a = Box a

unary :: Int -> Int
unary a = a

infixl 5 Box as :+:
infixl 5 unary as <->

expression = 1 <-> combine empty empty

pattern (1 :+: right) = right

use :: Int
use = combine 1 (pattern (Box 1))
