module Main where

import Prelude

import Data.Tuple (Tuple(..))
import Stream (Stream(..), count)

before :: Int -> Int
before n = plain (n + 1)

plain :: Int -> Int
plain limit = count (Stream \i done yield ->
  if i >= limit then done unit else yield (i + 1))

after :: Int -> Int
after n = plain (n + 1)

destructured :: Int -> Int
destructured limit =
  let
    Tuple n offset = Tuple (count (Stream \i done yield ->
      if i >= limit then done unit else yield (i + 1))) 2
  in n - offset
