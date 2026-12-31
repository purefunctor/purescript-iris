-- @inline Counter.Local.increment never
-- @inline Other.Local.double never
module Counter.Local where

import Prelude

increment :: Int -> Int
increment n = n + 1

double :: Int -> Int
double n = n * 2

step :: Int -> Int
step n = increment (double n)
