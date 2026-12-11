module Main where

class Pair a where
  first :: a
  second :: a

instance Pair Int where
  first = 1
  second = 2
  first = 3

class Single a where
  single :: a

instance Single Int where
  single :: Int
  single :: Int
  single = 1
