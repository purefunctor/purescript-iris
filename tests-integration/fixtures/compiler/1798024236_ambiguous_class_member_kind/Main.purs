module Main where

import Library (class Measure, measure)

data Unit = Unit

instance Measure Unit where
  measure _ = 0

x :: Int
x = measure Unit
