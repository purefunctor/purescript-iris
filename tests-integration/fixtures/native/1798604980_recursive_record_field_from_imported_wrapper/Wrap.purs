module Wrap where

import Prelude

pad :: Int -> Int -> Int -> Int
pad first second third = first + second + third

wrap :: (Int -> Int) -> Int -> Int
wrap handler = go
  where
  go value = if value > 100 then go (value - 100) else handler value
