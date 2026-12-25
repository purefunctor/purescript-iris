module Lib where

chained = 1

data Shape = Circle | Square

class Sized a where
  size :: a -> Int

add a b = a

infixl 6 add as +++
