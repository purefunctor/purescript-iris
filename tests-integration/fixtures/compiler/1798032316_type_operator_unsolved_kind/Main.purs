module Main where

foreign import data Any :: forall k. k

infixl 5 type Any as ^

type Prefix = Any Int Int
type Operator = Int ^ Int
