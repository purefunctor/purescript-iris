-- @inline export count arity=1
module Stream where

import Prelude

count :: (Int -> (Unit -> Int) -> (Int -> Int) -> Int) -> Int
count step =
  let
    loop i n = step i (\_ -> n) (\next -> loop next (n + 1))
  in loop 0 0

twice :: forall a. (a -> a) -> a -> a
twice f x = f (f x)
