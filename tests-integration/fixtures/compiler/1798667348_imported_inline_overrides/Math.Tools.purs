-- @inline export increment always
-- @inline export double never
module Math.Tools where

import Prelude

increment :: Int -> Int
increment x = x + 1

double :: Int -> Int
double x = x * 2

render :: forall a. Show a => a -> String -> String
render x suffix = show x <> suffix

combine :: (Int -> Int) -> Boolean -> Boolean -> Int
combine f c d = case (if c then f 1 else f 2) of
  x -> case (if d then f x else f (x + 1)) of
    y -> f (x * y) + f (x - y)
