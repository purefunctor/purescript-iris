-- @inline export scan arity=1
module Scan where

import Prelude

continue :: Boolean -> (Unit -> Int) -> Int -> Int
continue condition next result = if condition then next unit else result

scan :: (Int -> Int -> Boolean) -> (Int -> Int) -> Int -> Int -> Int
scan test f =
  let go limit i = continue (test i limit) (\_ -> go limit (i + 1)) (f i)
  in go
