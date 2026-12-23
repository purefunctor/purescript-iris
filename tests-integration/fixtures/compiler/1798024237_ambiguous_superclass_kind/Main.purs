module Main where

import Library (class Measure, measure)

x :: forall a. Measure a => a -> Int
x = measure
