module Main where

import Prelude

class Next a b | a -> b where next :: a -> b
instance Next Int Boolean where next value = value > 3
instance Next Boolean String where next value = if value then "yes" else "no"
instance Next String (Array Int) where next _ = [ 3 ]
instance Next (Array Int) Int where next _ = 4
a n x y = if n == 0 then "end" else b (n - 1) (next x) (next y)
b n x y = if n == 0 then show (next y) else a (n - 1) 1 (next x)
result = a 1 0 "s"
