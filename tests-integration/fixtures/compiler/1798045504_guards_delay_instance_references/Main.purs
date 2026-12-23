module Main where

import Prelude

class Walk a where
  walk :: a -> Int

limit :: Int
limit = 2

data Pattern = Pattern

instance Walk Pattern where
  walk
    | 2 <- limit = \_ -> 1
    | true = walk

data Several = Several

instance Walk Several where
  walk
    | limit > 0, limit > 1 = \_ -> 2
    | true = walk

data Alternative = Alternative

instance Walk Alternative where
  walk = case limit of
    n | n > 0, n > 1 -> \_ -> 3
    _ -> walk

walked :: Array Int
walked = [ walk Pattern, walk Several, walk Alternative ]
