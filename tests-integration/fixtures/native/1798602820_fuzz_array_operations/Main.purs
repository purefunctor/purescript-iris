module Main where

import Prelude

import Control.Monad.ST as ST
import Data.Array as Array
import Data.Array.ST as STA
import Data.Char (toCharCode)
import Data.Foldable (foldl, for_, traverse_)
import Data.Maybe (fromMaybe)
import Data.String as String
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

index :: Seed -> Array String -> Int
index seed array = below (Array.length array + 2) seed - 1

element :: Seed -> String
element seed = "e" <> show (below 40 seed)

persistentStep :: Seed -> Array String -> Array String
persistentStep seed array =
  let
    at = index (next seed) array
    item = element (next (next seed))
    count = below 6 (next (next (next seed)))
  in
    case below 17 seed of
      0 -> Array.snoc array item
      1 -> Array.cons item array
      2 -> fromMaybe array (Array.insertAt at item array)
      3 -> fromMaybe array (Array.deleteAt at array)
      4 -> fromMaybe array (Array.updateAt at item array)
      5 -> fromMaybe array (Array.modifyAt at (_ <> "!") array)
      6 -> Array.take (Array.length array - count) array
      7 -> Array.drop count array
      8 -> Array.reverse array
      9 -> Array.sort array
      10 -> Array.nub array
      11 -> Array.filter (\text -> String.length text `mod` 2 == 0) array
      12 -> Array.slice at (at + count) array
      13 -> array <> Array.take 3 array
      14 -> case Array.splitAt at array of
        { before, after } -> after <> before
      15 -> Array.sortBy (comparing String.length) array
      _ -> Array.zipWith (<>) array (Array.reverse array)

mutableSteps :: Seed -> Array String -> Array String
mutableSteps seed array = ST.run do
  target <- STA.thaw array
  for_ (Array.range 0 (below 8 seed)) \offset -> do
    let
      choice = next (Seed (offset * 7919 + below 100000 seed))
      at = below 8 (next choice) - 1
      item = element (next (next choice))
    case below 10 choice of
      0 -> void (STA.push item target)
      1 -> void (STA.pop target)
      2 -> void (STA.shift target)
      3 -> void (STA.unshift item target)
      4 -> void (STA.splice at (below 3 (next choice)) [ item, item <> "?" ] target)
      5 -> void (STA.poke at item target)
      6 -> void (STA.sortBy (comparing String.length) target)
      7 -> void (STA.pushAll [ item, "tail" ] target)
      8 -> void (STA.unshiftAll [ "head" ] target)
      _ -> do
        frozen <- STA.freeze target
        void (STA.pushAll (Array.take 2 frozen) target)
  STA.unsafeFreeze target

describe :: Array String -> String
describe array = show (Array.length array) <> show array

cases :: Int
cases = 3000

batch :: Int
batch = 250

loop :: Int -> Seed -> Array String -> Array String -> Int -> Array String -> Array String
loop step seed current previous hash lines
  | step >= cases = lines
  | otherwise =
      let
        stepped = persistentStep seed current
        changed = if below 4 (next (next (next (next seed)))) == 0 then mutableSteps (next (next (next (next (next seed))))) stepped else stepped
        bounded = if Array.length changed > 48 then Array.drop 24 changed else changed
        kept = if step `mod` 7 == 0 then current else previous
        updated = hashString (hashString hash (describe bounded)) (describe kept)
        reported = if step `mod` batch == batch - 1 then Array.snoc lines (show step <> " " <> show updated) else lines
      in
        loop (step + 1) (next (next (next (next (next (next seed)))))) bounded kept updated reported

main :: Effect Unit
main = do
  let initial = map (\number -> "e" <> show number) (Array.range 1 8)
  traverse_ log (loop 0 (Seed 1798602820) initial initial 17 [])
