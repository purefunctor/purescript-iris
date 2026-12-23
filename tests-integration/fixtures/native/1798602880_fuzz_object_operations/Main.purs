module Main where

import Prelude

import Control.Monad.ST as ST
import Data.Array as Array
import Data.Char (toCharCode)
import Data.Foldable (foldl, for_, traverse_)
import Data.Maybe (Maybe(..), fromMaybe)
import Data.String.CodeUnits (toCharArray)
import Effect (Effect)
import Effect.Console (log)
import Foreign.Object as Object
import Foreign.Object.ST as STObject
import Foreign.Object.ST.Unsafe (unsafeFreeze)

newtype Seed = Seed Int

next :: Seed -> Seed
next (Seed state) = Seed (state * 1103515245 + 12345)

below :: Int -> Seed -> Int
below bound (Seed state) = (state / 65536) `mod` bound

hashString :: Int -> String -> Int
hashString start text = foldl (\hash unit -> hash * 31 + unit) start (map toCharCode (toCharArray text))

fixedKeys :: Array String
fixedKeys = [ "0", "1", "2", "10", "007", "01", "-1", "", "a", "b", "zz", "4294967294", "4294967295", "1e3", "k" ]

key :: Seed -> String
key seed = case below 3 seed of
  0 -> fromMaybe "" (Array.index fixedKeys (below (Array.length fixedKeys) (next seed)))
  1 -> show (below 64 (next seed))
  _ -> "k" <> show (below 32 (next seed))

type Entry = { n :: Int, label :: String }

entry :: Int -> Entry
entry n = { n, label: "v" <> show n }

persistentStep :: Seed -> Object.Object Entry -> Object.Object Entry
persistentStep seed object =
  let
    chosen = key (next seed)
    value = entry (below 1000 (next (next (next seed))))
  in
    case below 9 seed of
      0 -> Object.insert chosen value object
      1 -> Object.insert chosen value object
      2 -> Object.delete chosen object
      3 -> Object.alter (map (\old -> entry (old.n + 1))) chosen object
      4 -> Object.update (\old -> if old.n > 500 then Nothing else Just (entry (old.n * 2))) chosen object
      5 -> Object.filter (\old -> old.n `mod` 3 /= 0) object
      6 -> Object.union (Object.singleton chosen value) object
      7 -> Object.mapWithKey (\name old -> if name == chosen then entry (old.n + 7) else old) object
      _ -> Object.filterKeys (_ /= chosen) object

mutableSteps :: Seed -> Object.Object Entry -> Object.Object Entry
mutableSteps seed object = ST.run do
  target <- Object.thawST object
  for_ (Array.range 0 (below 6 seed)) \offset -> do
    let choice = next (Seed (offset * 104729 + below 100000 seed))
    case below 3 choice of
      0 -> void (STObject.poke (key (next choice)) (entry offset) target)
      1 -> void (STObject.delete (key (next choice)) target)
      _ -> do
        found <- STObject.peek (key (next choice)) target
        void (STObject.poke "peeked" (fromMaybe (entry (-1)) found) target)
  unsafeFreeze target

describe :: Seed -> Object.Object Entry -> String
describe seed object =
  show object
    <> show (Object.size object)
    <> show (Object.lookup (key seed) object)
    <> show (Object.member (key (next seed)) object)
    <> show (Object.keys object)
    <> show (foldl (\total value -> total + value.n) 0 object)
    <> show (Object.fold (\total name value -> total + value.n * (if name == "a" then 2 else 1)) 0 object)

cases :: Int
cases = 3000

batch :: Int
batch = 250

loop :: Int -> Seed -> Object.Object Entry -> Object.Object Entry -> Int -> Array String -> Array String
loop step seed current previous hash lines
  | step >= cases = lines
  | otherwise =
      let
        stepped = persistentStep seed current
        changed = if below 4 (next (next (next (next seed)))) == 0 then mutableSteps (next (next (next (next (next seed))))) stepped else stepped
        kept = if step `mod` 5 == 0 then current else previous
        updated = hashString (hashString hash (describe (next (next seed)) changed)) (show kept)
        reported = if step `mod` batch == batch - 1 then Array.snoc lines (show step <> " " <> show updated) else lines
      in
        loop (step + 1) (next (next (next (next (next (next seed)))))) changed kept updated reported

main :: Effect Unit
main = traverse_ log (loop 0 (Seed 1798602880) Object.empty Object.empty 17 [])
