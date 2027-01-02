-- @inline export count arity=1
-- @inline export countWhile arity=2
-- @inline export countWith arity=3
-- @inline export countCase arity=3
module Stream where

import Prelude

count :: (Int -> (Unit -> Int) -> (Int -> Int) -> Int) -> Int
count step =
  let
    loop i n = step i (\_ -> n) (\next -> loop next (n + 1))
  in loop 0 0

twice :: forall a. (a -> a) -> a -> a
twice f x = f (f x)

countWhile :: { test :: Int -> Boolean } -> (Int -> (Unit -> Int) -> (Int -> Int) -> Int) -> Int
countWhile ops step = count \i done yield ->
  if ops.test i then step i done yield else done unit

type Steps = { slow :: Int -> Int, fast :: Int -> Int }

countWith :: Boolean -> Steps -> (Int -> (Unit -> Int) -> (Int -> Int) -> Int) -> Int
countWith fast ops step =
  let
    loop i n = step ((if fast then ops.fast else ops.slow) i) (\_ -> n) (\next -> loop next (n + 1))
  in loop 0 0

countCase :: Boolean -> Steps -> (Int -> (Unit -> Int) -> (Int -> Int) -> Int) -> Int
countCase fast ops step =
  let
    loop i n = step ((case fast of
      true -> ops.fast
      false -> ops.slow) i) (\_ -> n) (\next -> loop next (n + 1))
  in loop 0 0
