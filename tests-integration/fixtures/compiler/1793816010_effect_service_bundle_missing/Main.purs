module Main where

import Iris.Effect (Environment)
import Iris.Effect.Environment as Environment
import Services (First, Second, inferred, reading, repeated)

missing :: Environment First -> Int
missing = reading

missingInferred :: Environment First -> Int
missingInferred = inferred

missingRepeated :: Second
missingRepeated = repeated Environment.none
