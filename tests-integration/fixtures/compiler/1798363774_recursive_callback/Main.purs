module Main where

import Library (fold, observe)
import Prelude ((+), (*))

weighted :: Int -> Int -> Int -> Int
weighted scale seed = fold (\acc n -> acc + scale * n) (observe seed)
