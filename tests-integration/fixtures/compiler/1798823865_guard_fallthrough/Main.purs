-- @inline export count arity=1
module Main (fallthrough, classify) where

import Prelude

import Guards (select)

data Stream = Stream (Int -> (Unit -> Int) -> (Int -> Int) -> Int)

count :: Stream -> Int -> Int
count (Stream step) =
  let
    loop i n = step i (\_ -> n) (\next -> loop next (n + 1))
  in loop 0

fallthrough :: (Int -> Boolean) -> (Int -> Int) -> Int -> Int
fallthrough stop next limit = count (Stream step) 0
  where
  step i done yield = case i of
    n | n >= limit -> done unit
      | stop n -> done unit
    _ -> yield (next i)

classify :: (Int -> Boolean) -> (Int -> Int) -> Int -> Int
classify test read n = select test (_ + 7) (_ - 3) (read n)
