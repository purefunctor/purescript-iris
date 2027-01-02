module Main where

import Data.Array (head)
import Data.Maybe (Maybe(..))

pick :: Array Int -> Boolean -> Int
pick xs b = case head xs, b of
  Just x, true -> x
  Just _, false -> 1
  Nothing, _ -> 2
