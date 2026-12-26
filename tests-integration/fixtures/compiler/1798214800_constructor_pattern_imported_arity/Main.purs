module Main where

import Lib (T(..))

f :: (Int -> T) -> Int
f (T a) = a

g :: T -> Int
g (T a b c) = a
