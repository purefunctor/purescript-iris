module Main where

import Prelude

import Data.Array as Array
import Data.Enum (enumFromTo, fromEnum, pred, succ, toEnum)
import Data.Int (fromString, fromStringAs, hexadecimal, octal, binary, pow, quot, rem, toNumber, toStringAs)
import Data.Int as Int
import Data.Maybe (Maybe(..))
import Data.Tuple (Tuple(..))
import Data.Unfoldable (replicate, unfoldr)
import Data.Unfoldable1 (range, unfoldr1)
import Effect (Effect)
import Effect.Console (log)

main :: Effect Unit
main = do
  log (show (toStringAs hexadecimal 255) <> show (toStringAs binary (-5)) <> show (toStringAs octal 0) <> toStringAs hexadecimal (-2147483648))
  log (show (fromString "42") <> show (fromString "-17") <> show (fromString "+3") <> show (fromString "4x") <> show (fromString "") <> show (fromString "99999999999"))
  log (show (fromStringAs hexadecimal "fF") <> show (fromStringAs binary "102") <> show (fromString "2147483647") <> show (fromString "-2147483648"))
  log (show (quot 7 (-2)) <> show (rem (-7) 2) <> show (quot 5 0) <> show (pow 2 10) <> show (pow 3 40) <> show (pow 2 (-1)))
  log (show (toNumber 7) <> " " <> show (Int.fromNumber 3.0) <> show (Int.fromNumber 3.5) <> show (Int.fromNumber 1.0e10))
  log (show (fromEnum 'A') <> show (toEnum 66 :: Maybe Char) <> show (succ 'y') <> show (pred 'b') <> show (enumFromTo 'a' 'e' :: Array Char))
  log (show (enumFromTo 3 8 :: Array Int) <> show (enumFromTo 5 1 :: Array Int))
  log (show (unfoldr (\n -> if n > 5 then Nothing else Just (Tuple (n * n) (n + 1))) 1 :: Array Int))
  log (show (unfoldr1 (\n -> Tuple n (if n < 4 then Just (n + 1) else Nothing)) 1 :: Array Int))
  log (show (replicate 3 "z" :: Array String) <> show (range 2 5 :: Array Int) <> show (Array.length (replicate 0 1 :: Array Int)))
  log (show (Int.even 4) <> show (Int.odd 4) <> show (Int.parity 3 == Int.Odd))
