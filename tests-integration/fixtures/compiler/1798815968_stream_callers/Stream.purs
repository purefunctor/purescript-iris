-- @inline export count arity=1
module Stream where

import Prelude

data Stream = Stream (Int -> (Unit -> Int) -> (Int -> Int) -> Int)

count :: Stream -> Int
count (Stream step) =
  let
    loop i n = step i (\_ -> n) (\next -> loop next (n + 1))
  in loop 0 0
