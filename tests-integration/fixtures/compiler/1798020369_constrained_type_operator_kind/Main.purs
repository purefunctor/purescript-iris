module Main where

import Prelude

data Pair :: Show Int => Type -> Type -> Type
data Pair a b = Pair

infixr 4 type Pair as :*:

data Box = Box (Int :*: String)
