module Main where

import Prelude

both :: Boolean -> Boolean -> Boolean
both a b =
  a &&
    ((case b of
        true -> true
        false -> false) &&
      b)

sum :: Number -> Number
sum x =
  x + x + x + x + x + x + x + x + x + x + x + x +
  x + x + x + x + x + x + x + x + x + x + x + x +
  x + x + x + x + x + x + x + x + x + x + x
