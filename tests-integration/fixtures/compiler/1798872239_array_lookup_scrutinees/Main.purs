module Main where

import Prelude

import Data.Array (head, index, last)
import Data.Maybe (Maybe(..))

pick :: Array Int -> Int -> Int
pick xs i = case head xs, index xs i, last xs of
  Just 1, Just x, Just y | x > y -> x
  Just a, Just x, Just y -> a + x - y
  Just a, Nothing, Just y -> a - y
  Nothing, Nothing, Nothing -> 0
  _, _, _ -> 42
