module Main where

import Prelude

import Data.Maybe (Maybe, maybe)
import Stream (count, twice)

advance :: (Int -> Maybe Int) -> Int -> Int
advance next limit = count \i done yield ->
  if i >= limit then done unit
  else yield (maybe (i + 1) (\step -> step + i) (next i))

doubleStep :: { step :: Int -> Int } -> Int -> Int
doubleStep input limit = count \i done yield ->
  if i >= limit then done unit else yield (twice input.step i)
