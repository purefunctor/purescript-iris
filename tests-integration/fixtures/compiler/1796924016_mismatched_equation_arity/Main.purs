module Main where

topLevel = 1
topLevel x = 2

localWhere =
  let
    y = 1
    y x = 2
  in
    y

class Convert a where
  convert :: a -> Int

instance Convert Int where
  convert = \_ -> 1
  convert x = 2
