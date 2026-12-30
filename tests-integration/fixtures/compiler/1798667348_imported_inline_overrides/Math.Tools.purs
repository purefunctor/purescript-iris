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
