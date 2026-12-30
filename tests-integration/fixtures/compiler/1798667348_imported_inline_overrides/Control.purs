-- @inline export twice always
module Control where

import Math.Tools (double, increment)

step :: Int -> Int
step x = double (increment x)

twice :: Int -> Int
twice = double

again :: Int -> Int
again = twice
