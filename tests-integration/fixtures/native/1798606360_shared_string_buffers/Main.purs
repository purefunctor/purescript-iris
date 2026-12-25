module Main where

import Prelude

import Data.Array as Array
import Data.Foldable (foldl)
import Data.Maybe (Maybe(..))
import Data.String as String
import Data.String.CodePoints as CP
import Data.String.CodeUnits as CU
import Effect (Effect)
import Effect.Console (log)
import Foreign.Object as Object

appended :: String
appended = foldl (\acc index -> acc <> show index) "" (Array.range 1 200)

prepended :: String
prepended = Array.foldr (\index acc -> show index <> acc) "" (Array.range 1 200)

countUnits :: Int -> String -> Int
countUnits count string = case CU.uncons string of
  Nothing -> count
  Just { tail } -> countUnits (count + 1) tail

countPoints :: Int -> String -> Int
countPoints count string = case CP.uncons string of
  Nothing -> count
  Just { tail } -> countPoints (count + 1) tail

ending :: String -> String
ending string = CU.drop (CU.length string - 12) string

main :: Effect Unit
main = do
  let first = appended <> "first"
  let second = appended <> "second"
  log (ending first <> " " <> ending second)
  let doubled = appended <> appended
  log (show (CU.length doubled) <> " " <> CU.take 12 (CU.drop (CU.length appended - 6) doubled))
  let front = "front" <> prepended
  let back = "back" <> prepended
  log (CU.take 12 front <> " " <> CU.take 12 back)
  let local = foldl (\acc index -> acc <> show index) "" (Array.range 1 300)
  let localFirst = local <> "x"
  let localSecond = local <> "y"
  log (ending localFirst <> " " <> ending localSecond <> " " <> ending (local <> local))
  let tail = CU.drop 1 local
  let small = CU.take 70 (CU.drop 300 local)
  log (show (tail == CU.drop 1 local) <> " " <> show (compare tail local) <> " " <> small)
  log (show (countUnits 0 appended) <> " " <> show (countUnits 0 (CU.drop 100 prepended)))
  let pairs = foldl (\acc _ -> acc <> "\xD83D\xDE00") "" (Array.range 1 100)
  let split = CU.drop 1 pairs
  log (show (countPoints 0 pairs) <> " " <> show (countPoints 0 split) <> " " <> show (CU.take 3 split))
  log (show (CP.take 2 (CU.drop 3 pairs)) <> " " <> show (String.toUpper (CU.drop 590 local)))
  let key = CU.drop 100 appended
  let object = Object.singleton key 1
  log (show (Object.lookup (CU.drop 100 appended) object) <> " " <> show (Object.lookup (CU.drop 99 appended) object))
  log (show (String.indexOf (String.Pattern "199200") appended) <> " " <> String.joinWith "," [ ending tail, small ])
