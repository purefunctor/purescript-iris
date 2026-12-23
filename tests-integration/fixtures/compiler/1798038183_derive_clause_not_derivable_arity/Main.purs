module Main where

class Binary a b

data Constant = Constant
  derive (Partial)

data Box = Box Int
  derive (Binary)

newtype Wrapper = Wrapper Int
  derive (Binary)
