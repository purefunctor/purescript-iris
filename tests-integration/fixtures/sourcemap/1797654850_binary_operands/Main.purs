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

data Triple = Triple Int Int Int

select :: Boolean -> Triple -> Int
select flag triple = case triple of
  Triple first second third ->
    if flag then first else second * third
