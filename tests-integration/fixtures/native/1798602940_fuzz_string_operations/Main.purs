module Main where

import Prelude

import Data.Array as Array
import Data.Char (toCharCode)
import Data.Enum (fromEnum)
import Data.Foldable (foldl, intercalate, traverse_)
import Data.Maybe (fromMaybe)
import Data.String as String
import Data.String.CodePoints as CodePoints
import Data.String.CodeUnits as CodeUnits
import Data.String.Pattern (Pattern(..), Replacement(..))
import Effect (Effect)
import Effect.Console (log)

newtype Seed = Seed Int

next :: Seed -> Seed
next (Seed state) = Seed (state * 1103515245 + 12345)

below :: Int -> Seed -> Int
below bound (Seed state) = (state / 65536) `mod` bound

hashString :: Int -> String -> Int
hashString start text = foldl (\hash unit -> hash * 31 + unit) start (map toCharCode (CodeUnits.toCharArray text))

pieces :: Array String
pieces = [ "a", "b", "A", "ab", "ba", " ", "\t", "é", "É", "Ł", "ź", "ß", "ÿ", "😀", "𝄞", "-", "--", "0", "x" ]

text :: Seed -> Int -> String
text seed count
  | count <= 0 = ""
  | otherwise = fromMaybe "" (Array.index pieces (below (Array.length pieces) seed)) <> text (next seed) (count - 1)

describe :: Seed -> String -> String
describe seed subject =
  let
    needle = text (next seed) (1 + below 2 seed)
    at = below (String.length subject + 3) (next (next seed)) - 1
    replacement = text (next (next (next seed))) (below 3 (next (next (next (next seed)))))
  in
    intercalate "|"
      [ show (String.length subject) <> show (CodePoints.length subject)
      , show (String.indexOf (Pattern needle) subject) <> show (String.lastIndexOf (Pattern needle) subject)
      , show (CodeUnits.indexOf' (Pattern needle) at subject) <> show (CodePoints.indexOf' (Pattern needle) at subject)
      , show (String.contains (Pattern needle) subject)
      , show (String.split (Pattern needle) subject)
      , String.replace (Pattern needle) (Replacement replacement) subject
      , String.replaceAll (Pattern needle) (Replacement replacement) subject
      , String.toUpper subject
      , String.toLower subject
      , String.trim subject
      , CodeUnits.take at subject <> "/" <> CodeUnits.drop at subject
      , CodePoints.take at subject <> "/" <> CodePoints.drop at subject
      , show (CodePoints.splitAt at subject)
      , show (String.stripPrefix (Pattern needle) subject) <> show (String.stripSuffix (Pattern needle) subject)
      , show (CodeUnits.charAt at subject)
      , show (map fromEnum (CodePoints.codePointAt at subject))
      , show (map fromEnum (CodePoints.toCodePointArray subject))
      , show (compare subject needle)
      , String.joinWith needle [ subject, replacement, subject ]
      , show (CodePoints.takeWhile (\point -> fromEnum point < 128) subject)
      ]

cases :: Int
cases = 3000

batch :: Int
batch = 250

loop :: Int -> Seed -> Int -> Array String -> Array String
loop step seed hash lines
  | step >= cases = lines
  | otherwise =
      let
        subject = text seed (below 12 (next seed))
        updated = hashString hash (describe (next (next seed)) subject)
        reported = if step `mod` batch == batch - 1 then Array.snoc lines (show step <> " " <> show updated) else lines
      in
        loop (step + 1) (next (next (next (next (next (next (next seed))))))) updated reported

main :: Effect Unit
main = traverse_ log (loop 0 (Seed 1798602940) 17 [])
