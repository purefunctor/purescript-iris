module Main where

import Data.Function (($), (#))
import Iris.Unique (Key, class Unique, unique)

capture :: Unique Int => Int -> Key Int
capture _ = unique

operator :: Key Int
operator = capture $ 1

flipped :: Key Int
flipped = 1 # capture
