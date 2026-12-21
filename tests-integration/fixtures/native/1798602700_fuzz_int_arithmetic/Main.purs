module Main where

import Prelude

import Data.Array as Array
import Data.Char (toCharCode)
import Data.Foldable (foldl, intercalate, traverse_)
import Data.Int as Int
import Data.Maybe (fromMaybe)
import Data.String.CodeUnits (toCharArray)
import Effect (Effect)
import Effect.Console (log)

newtype Seed = Seed Int

next :: Seed -> Seed
next (Seed state) = Seed (state * 1103515245 + 12345)

below :: Int -> Seed -> Int
below bound (Seed state) = (state / 65536) `mod` bound

hashString :: Int -> String -> Int
hashString start text = foldl (\hash unit -> hash * 31 + unit) start (map toCharCode (toCharArray text))

interesting :: Array Int
interesting = [ 0, 1, -1, 2, -2, 7, -7, 10, 16, top, bottom, top - 1, bottom + 1, 65536, -65536, 46341, -46341, 1000000007 ]

pick :: Seed -> Int
pick seed = case below 4 seed of
  0 -> fromMaybe 0 (Array.index interesting (below (Array.length interesting) (next seed)))
  1 -> below 200 (next seed) - 100
  _ -> case next (next seed) of
    Seed state -> state

divisions :: Int -> Int -> String
divisions left right
  | left == bottom && right == -1 = "wraps"
  | otherwise = show (left / right) <> " " <> show (left `mod` right) <> " " <> show (div left right * right + mod left right == left)

remainders :: Int -> Int -> String
remainders left right
  | right == 0 = "undefined"
  | otherwise = show (Int.quot left right) <> " " <> show (Int.rem left right)

describe :: Int -> Int -> String
describe left right = intercalate " "
  [ show (left + right)
  , show (left - right)
  , show (left * right)
  , show (negate left)
  , divisions left right
  , remainders left right
  , show (Int.quot left 0)
  , show (compare left right)
  , show (max left right) <> show (min left right)
  , show (Int.even left) <> show (Int.odd right)
  , Int.toStringAs Int.hexadecimal left
  , Int.toStringAs Int.binary right
  , show (Int.fromStringAs Int.octal (Int.toStringAs Int.octal left))
  , show (Int.fromString (show right))
  , show (Int.toNumber left / 3.0)
  , show (Int.round (Int.toNumber left / 7.0))
  , show (Int.floor (Int.toNumber right * 0.75))
  , show (Int.ceil (Int.toNumber right / 1.5))
  , show (Int.fromNumber (Int.toNumber left * 2.0))
  ]

cases :: Int
cases = 4000

batch :: Int
batch = 250

loop :: Int -> Seed -> Int -> Array String -> Array String
loop index seed hash lines
  | index >= cases = lines
  | otherwise =
      let
        left = pick seed
        rightSeed = next (next (next seed))
        right = pick rightSeed
        updated = hashString hash (describe left right)
        reported = if index `mod` batch == batch - 1 then Array.snoc lines (show index <> " " <> show updated) else lines
      in
        loop (index + 1) (next (next (next rightSeed))) updated reported

main :: Effect Unit
main = do
  log (describe 7 (-2))
  log (describe bottom (-1))
  log (describe top 2)
  traverse_ log (loop 0 (Seed 20261222) 17 [])
