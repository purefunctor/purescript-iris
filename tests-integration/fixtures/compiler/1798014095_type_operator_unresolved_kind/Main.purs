module Main where

foreign import data Unresolved :: Missing

infixl 5 type Unresolved as ^

type Operator = Int ^ Int
