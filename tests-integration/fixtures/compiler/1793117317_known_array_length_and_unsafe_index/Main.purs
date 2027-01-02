module Main where

import Prelude

import Data.Array (index, length, unsafeIndex)
import Data.Function.Uncurried (Fn2, runFn2)
import Data.Maybe (Maybe(..))
import Foreign.Object (Object)
import Foreign.Object.Unsafe as Object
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

callAt :: Array (Int -> Int) -> Int -> Int
callAt values i = unsafePartial (unsafeIndex values i) 7

callPair :: Array (Fn2 Int Int Int) -> Int -> Int
callPair values i = runFn2 (unsafePartial (unsafeIndex values i)) 3 7

callKey :: Object (Int -> Int) -> String -> (Int -> Int) -> Int
callKey values key argument = Object.unsafeIndex values key (argument 3)

lookupKey :: Object Int -> String -> Int
lookupKey values = Object.unsafeIndex values
