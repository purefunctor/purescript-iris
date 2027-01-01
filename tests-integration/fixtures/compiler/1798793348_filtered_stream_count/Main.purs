-- @inline export count arity=1
-- @inline export select arity=1
-- @inline export first arity=1
-- @inline export opaque never
module Main (countWhere, countTable, search, skip, countWith) where

import Prelude

import Data.Array (length)
import Data.Maybe (Maybe(..))
import Data.Tuple (Tuple(..), fst)

data Stream = Stream (Int -> (Unit -> Int) -> (Int -> Int) -> Int)

select :: (Int -> Boolean) -> Stream -> Stream
select keep (Stream step) = Stream \start done yield ->
  let
    seek i = step i done \next ->
      if keep next then yield next else seek next
  in seek start

count :: Stream -> Int
count (Stream step) =
  let
    loop i n = step i (\_ -> n) (\next -> loop next (n + 1))
  in loop 0 0

countWhere :: (Int -> Boolean) -> Int -> Int
countWhere keep limit = count (select keep (Stream step))
  where
  step i done yield = if i == limit then done unit else yield (i + 1)

first :: Stream -> Int
first (Stream step) = step 0 (\_ -> -1) identity

opaque :: Int -> Int
opaque x = x + 1

table :: Array Int
table = [ opaque 2, 3 ]

countTable :: (Int -> Boolean) -> Int
countTable keep = count (select keep (Stream step))
  where
  step i done yield = if i == length table * 50000 then done unit else yield (i + 1)

search :: (Int -> Int) -> Int
search read = first (select (\i -> read i > 1) (Stream step))
  where
  step i done yield = if i == length table * 50000 then done unit else yield (i + 1)

config :: { seed :: Tuple Int Int, limit :: Int }
config = { seed: Tuple 1 2, limit: 100000 }

skip :: (Int -> Int) -> Int
skip read = first (select (\i -> read i > 1) (Stream step))
  where
  step i done yield = if fst (Tuple (i == config.limit) i) then done unit else yield (i + 1)

countWith :: Maybe (Int -> Boolean) -> Int -> Int
countWith predicate limit = count (select
  ( let
      keep
        | Just f <- predicate = f
        | otherwise = \_ -> true
    in keep
  )
  (Stream \i done yield -> if i >= limit then done unit else yield (i + 1)))
