module Main where

import Data.Maybe (Maybe)
import Library (capture, keep, twice)
import Prelude (class Eq, eq, negate, otherwise)

partial :: Int -> Array Int
partial n = let f = capture n in [ f 2, f 3 ]

discarded :: Boolean -> Int
discarded b
  | b = keep 42 (capture (-1) 0)
  | otherwise = 7

shared :: Int -> Array { value :: Int }
shared n = twice { value: n }

captured :: Int -> Int -> { value :: Int }
captured n = keep { value: n }

data Middle = Empty | Item Int

derive instance eqMiddle :: Eq Middle

type Row = { first :: Int, middle :: Maybe Middle, last :: String }

same :: Row -> Row -> Boolean
same x y = eq x y
