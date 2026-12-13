module Main where

import Capabilities (First, Second, inferred, reading, repeated)

missing :: Record (first :: First) -> Int
missing = reading

missingInferred :: Record (first :: First) -> Int
missingInferred = inferred

missingRepeated :: Second
missingRepeated = repeated {}
