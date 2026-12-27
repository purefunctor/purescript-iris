module Main where

import Prelude

import Data.Array (head, index, length, unsafeIndex)
import Data.Maybe (Maybe(..))
import Partial.Unsafe (unsafePartial)

arrayLength :: Array String -> Int
arrayLength values = length values

firstValue :: Array String -> String
firstValue values = unsafePartial (unsafeIndex values 0)

lastValue :: Array String -> String
lastValue values = unsafePartial (unsafeIndex values (length values - 1))

indexWith :: Partial => Array String -> Int -> String
indexWith values = unsafeIndex values

readTwice :: Array String -> Int -> String
readTwice values i = case index values i of
  Just x -> x <> x
  Nothing -> "missing"

firstOrEmpty :: Array String -> String
firstOrEmpty values = case head values of
  Nothing -> ""
  Just x -> x
