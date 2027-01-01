-- @inline Scan.continue arity=3
module Main where

import Prelude

import Data.Ord (greaterThan)
import Scan (scan)

search :: (Int -> Int) -> Int -> Int
search f limit = scan (<) f limit 0

section :: (Int -> Int) -> Int -> Int
section f = add (f 3)

compareFrom :: (Int -> Number) -> Number -> Boolean
compareFrom f = greaterThan (f 5)

offset :: Int -> Int
offset = add 2147483647

above :: Number -> Boolean
above = greaterThan 1.0

different :: Number -> Boolean
different = notEq 1.0
