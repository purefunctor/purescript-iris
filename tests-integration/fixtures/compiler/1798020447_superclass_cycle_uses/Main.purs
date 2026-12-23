module Main where

import Library (class Growing, class Second, growing, measure)

importedGrowing :: forall a. Growing a => a -> Int
importedGrowing value = growing value

importedMeasure :: forall a. Second a => a -> Int
importedMeasure value = measure value
