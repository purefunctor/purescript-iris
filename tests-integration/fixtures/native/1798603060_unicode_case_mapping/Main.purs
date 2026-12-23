module Main where

import Prelude

import Data.Array as Array
import Data.Char (toCharCode)
import Data.Enum (toEnum)
import Data.Foldable (foldl, traverse_)
import Data.Maybe (maybe)
import Data.String as String
import Data.String.CodePoints as CodePoints
import Data.String.CodeUnits (toCharArray)
import Effect (Effect)
import Effect.Console (log)

hashString :: Int -> String -> Int
hashString start text = foldl (\hash unit -> hash * 31 + unit) start (map toCharCode (toCharArray text))

character :: Int -> String
character code = maybe "" CodePoints.singleton (toEnum code)

blockSize :: Int
blockSize = 65536

summarize :: Int -> String
summarize block =
  let
    codes = Array.range (block * blockSize) (block * blockSize + blockSize - 1)
    step { upper, lower, changed } code =
      let
        text = character code
        upperText = String.toUpper text
        lowerText = String.toLower text
      in
        { upper: hashString upper upperText
        , lower: hashString lower lowerText
        , changed: changed + (if upperText /= text || lowerText /= text then 1 else 0)
        }
    result = foldl step { upper: 17, lower: 17, changed: 0 } codes
  in
    show block <> " " <> show result.changed <> " " <> show result.upper <> " " <> show result.lower

main :: Effect Unit
main = do
  traverse_ (log <<< summarize) (Array.range 0 16)
  traverse_ (\text -> log (String.toLower text <> " " <> String.toUpper text))
    [ "ΟΔΥΣΣΕΥΣ", "Σ", "ΑΣ", "ΑΣ Β", "ΑΣ.", "Α.Σ", "ΑΣ'Β", "ﬁ ŉ ǆ ա", "İstanbul ı", "ŁÓDŹ ŽLUŤOUČKÝ ĹŇ", "straße ǰ ΐ", "𐐀𐐨 𞤀", "\xD800x" ]
