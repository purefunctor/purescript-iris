module Main where

import Library (Counter, Knot, counter, knot)

deferred :: Counter
deferred = counter 3

strict :: Knot
strict = knot 5
