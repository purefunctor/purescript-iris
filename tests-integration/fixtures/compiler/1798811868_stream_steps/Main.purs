-- @inline export count arity=1
module Main (plain, guarded, destructured, consecutive) where

import Prelude

import Data.Tuple (Tuple(..))

data Stream = Stream (Int -> (Unit -> Int) -> (Int -> Int) -> Int)

count :: Stream -> Int
count (Stream step) =
  let
    loop i n = step i (\_ -> n) (\next -> loop next (n + 1))
  in loop 0 0

plain :: Int -> Int
plain limit = count (Stream \i done yield ->
  if i >= limit then done unit else yield (i + 1))

guarded :: (Int -> Boolean) -> Int -> Int
guarded stop limit = count (Stream step)
  where
  step i done yield
    | i >= limit = done unit
    | stop i = done unit
    | otherwise = yield (i + 1)

destructured :: (Int -> Int) -> Int -> Int
destructured advance limit = count (Stream step)
  where
  step i done yield =
    let Tuple next end = Tuple (advance i) limit
    in if i >= end then done unit else yield next

consecutive :: (Int -> Boolean) -> Int -> Int
consecutive keep limit = count (Stream step)
  where
  step i done yield
    | i < limit, keep i = yield (i + 1)
    | otherwise = done unit
