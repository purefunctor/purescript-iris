module Main where

import Prelude

import Data.Array (index, length)
import Data.Maybe (Maybe(..), maybe)

sample :: (Int -> Int) -> { values :: Array Int, score :: Int }
sample read =
  let
    values = [ read 7, 12, read 3 ]
    score = case index values (length values - 2) of
      Just n -> n + length values
      Nothing -> 0
  in { values, score }

choose :: (Int -> Int) -> Array Int
choose read =
  let values = [ read 2, read 4 ]
  in if length values == 2 then values else []

lookupShared :: (Int -> Int) -> Array (Maybe Int)
lookupShared read =
  let values = [ read 8, 11, read 19 ]
  in [ index values (-1), index values 1, index values 2, index values 3 ]

miss :: (Int -> Int) -> Maybe Int
miss read =
  let values = [ read 4, read 7 ]
  in index values 2

inner :: Array Int
inner = [ 3, 5, 7 ]

outer :: Array (Array Int)
outer = [ [ 1 ], inner ]

selected :: Maybe (Array Int)
selected = index outer 1

size :: Maybe Int
size = map length (index outer 1)

lookupCallback :: { run :: Int -> Int } -> Int
lookupCallback row = (\run -> maybe 0 (\f -> f 7) (index [ run ] 0)) row.run

sharedCallback :: (Int -> Int) -> { run :: Int -> Int } -> Int
sharedCallback other row = row.run # \run ->
  let callbacks = [ other, run ]
  in maybe 0 (\f -> f 9) (index callbacks 1)
