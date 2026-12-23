module Main where

import Library (class Measure, measure)

class (Measure a, Growing (Array a)) <= Growing a

useMeasure :: forall a. Growing a => a -> Int
useMeasure value = measure value
