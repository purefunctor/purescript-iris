module Main where

import Prelude

import Data.Array (index, length)
import Data.Maybe (Maybe(..))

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
