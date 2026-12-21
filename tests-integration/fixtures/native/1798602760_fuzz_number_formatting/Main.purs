module Main where

import Prelude

import Data.Array as Array
import Data.Char (toCharCode)
import Data.Foldable (foldl, intercalate, traverse_)
import Data.Int as Int
import Data.Maybe (Maybe(..), fromMaybe)
import Data.Number as Number
import Data.Number.Format (exponential, fixed, precision, toStringWith)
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

scale :: Int -> Number -> Number
scale exponent value
  | exponent > 0 = scale (exponent - 1) (value * 2.0)
  | exponent < 0 = scale (exponent + 1) (value * 0.5)
  | otherwise = value

interesting :: Array Number
interesting = [ 0.0, -0.0, 1.0, -1.0, 0.1, 0.5, 1.5, 2.5, 1.005, 123.456, 1.0e21, 9.999999999999999e20, 1.0e-7, 5.0e-324, 1.7976931348623157e308, 2.220446049250313e-16, 0.3, 4.35, 1.45 ]

pick :: Seed -> Number
pick seed = case below 3 seed of
  0 -> fromMaybe 0.0 (Array.index interesting (below (Array.length interesting) (next seed)))
  1 -> Int.toNumber (below 2000000 (next seed) - 1000000) / Int.toNumber (1 + below 1000 (next (next seed)))
  _ ->
    let
      high = Int.toNumber (below 1048576 (next seed))
      low = Int.toNumber (below 1073741824 (next (next seed)))
      mantissa = 4503599627370496.0 + high * 4294967296.0 + low
      sign = if below 2 (next (next (next seed))) == 0 then 1.0 else -1.0
    in
      sign * scale (below 400 (next (next (next (next seed)))) - 252) mantissa

describe :: Seed -> Number -> String
describe seed value = intercalate " "
  [ show value
  , show (Number.fromString (show value) == Just value)
  , toStringWith (fixed (below 21 seed)) value
  , toStringWith (precision (1 + below 21 (next seed))) value
  , toStringWith (exponential (below 21 (next (next seed)))) value
  , show (Number.round value) <> show (Number.floor value) <> show (Number.ceil value) <> show (Number.trunc value)
  , show (Number.abs value) <> show (Number.sqrt (Number.abs value))
  , show (value * 3.0 + 0.1)
  , show (Number.remainder value 7.0)
  ]

cases :: Int
cases = 3000

batch :: Int
batch = 250

loop :: Int -> Seed -> Int -> Array String -> Array String
loop index seed hash lines
  | index >= cases = lines
  | otherwise =
      let
        value = pick seed
        updated = hashString hash (describe (next (next (next (next (next seed))))) value)
        reported = if index `mod` batch == batch - 1 then Array.snoc lines (show index <> " " <> show updated) else lines
      in
        loop (index + 1) (next (next (next (next (next (next (next (next seed)))))))) updated reported

main :: Effect Unit
main = traverse_ log (loop 0 (Seed 1798602760) 17 [])
