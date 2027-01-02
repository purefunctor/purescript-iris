module Main where

import Prelude

import Data.Char (toCharCode)
import Data.Enum (fromEnum)

codes :: Array Int
codes = [ toCharCode bottom, fromEnum 'é', toCharCode '\xE000', toCharCode top ]

dynamic :: (Int -> Char) -> Int
dynamic read = toCharCode (read 3)

discard :: (Int -> Char) -> Int
discard read = toCharCode (let _ = read 4 in 'a')
