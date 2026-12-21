module Main where

import Prelude

import Data.Maybe (Maybe(..))
import Data.String as String
import Data.String.CodePoints as CodePoints
import Data.String.CodeUnits as CodeUnits
import Data.String.Pattern (Pattern(..), Replacement(..))
import Data.String.Unsafe as Unsafe
import Effect (Effect)
import Effect.Console (log)

main :: Effect Unit
main = do
  let text = "Hello, wörld! 😀 bye"
  log (CodeUnits.singleton 'x' <> CodeUnits.fromCharArray [ 'a', 'b' ] <> show (CodeUnits.toCharArray "xyz"))
  log (show (CodeUnits.charAt 1 text) <> show (CodeUnits.charAt 99 text) <> show (CodeUnits.toChar "q") <> show (CodeUnits.toChar "qq"))
  log (show (CodeUnits.length text) <> " " <> show (CodePoints.length text))
  log (show (CodeUnits.countPrefix (_ /= ',') text))
  log (show (CodeUnits.indexOf (Pattern "o") text) <> show (CodeUnits.indexOf (Pattern "zz") text) <> show (CodeUnits.indexOf (Pattern "") text))
  log (show (CodeUnits.indexOf' (Pattern "o") 5 text) <> show (CodeUnits.indexOf' (Pattern "o") 99 text) <> show (CodeUnits.indexOf' (Pattern "") 3 text))
  log (show (CodeUnits.lastIndexOf (Pattern "o") text) <> show (CodeUnits.lastIndexOf (Pattern "") text))
  log (show (CodeUnits.lastIndexOf' (Pattern "o") 6 text) <> show (CodeUnits.lastIndexOf' (Pattern "o") (-3) text) <> show (CodeUnits.lastIndexOf' (Pattern "") 99 text))
  log (CodeUnits.take 5 text <> "|" <> CodeUnits.take (-1) text <> "|" <> CodeUnits.drop 14 text <> "|" <> CodeUnits.drop (-2) "ab")
  log (CodeUnits.slice 2 5 text <> "|" <> CodeUnits.slice (-3) (-1) text <> "|" <> CodeUnits.slice 5 2 text)
  let parts = CodeUnits.splitAt 3 "abcdef"
  log (parts.before <> "/" <> parts.after <> " " <> (CodeUnits.splitAt (-1) "ab").after <> (CodeUnits.splitAt 9 "ab").before)
  log (String.replace (Pattern "o") (Replacement "0") text)
  log (String.replaceAll (Pattern "o") (Replacement "[$&]") text)
  log (String.replace (Pattern "") (Replacement "^") "ab" <> " " <> String.replaceAll (Pattern "") (Replacement "-") "ab")
  log (String.replace (Pattern "l") (Replacement "<$`|$'|$$>") "hello")
  log (show (String.split (Pattern ", ") text) <> show (String.split (Pattern "") "abc") <> show (String.split (Pattern ",") "") <> show (String.split (Pattern "") ""))
  log (String.toLower "MiXeD Ünïcödé ΑΒΓ ДЖ" <> " " <> String.toUpper "mixed ünïcödé αβγ дж")
  log ("[" <> String.trim " \t\n padded \x00A0\x3000 " <> "]")
  log (String.joinWith ", " [ "a", "b", "c" ] <> String.joinWith "-" [])
  log (show (String.localeCompare "apple" "banana") <> show (String.localeCompare "b" "a") <> show (String.localeCompare "same" "same"))
  log (show (String.null "") <> show (String.stripPrefix (Pattern "He") text) <> show (String.stripSuffix (Pattern "bye") text))
  log (show (String.contains (Pattern "wör") text))
  log (show (Unsafe.charAt 4 text) <> show (Unsafe.char "z"))
  log (show (CodePoints.toCodePointArray text))
  log (CodePoints.fromCodePointArray (CodePoints.toCodePointArray "a😀b") <> CodePoints.singleton (CodePoints.codePointFromChar 'Z'))
  log (show (CodePoints.codePointAt 15 text) <> show (CodePoints.codePointAt 14 text) <> show (CodePoints.codePointAt 99 text))
  log (CodePoints.take 16 text <> "|" <> CodePoints.drop 16 text)
  log (show (CodePoints.countPrefix (_ /= CodePoints.codePointFromChar ' ') text))
  log (show (CodePoints.indexOf (Pattern "bye") text) <> show (CodePoints.uncons "😀x"))
  log (show (map (\c -> c == Just 'b') [ CodeUnits.charAt 1 "abc" ]))
  log (String.toLower "ŁÓDŹ ŽLUŤOUČKÝ ĹŇ" <> " " <> String.toUpper "łódź žluťoučký ĺň")
