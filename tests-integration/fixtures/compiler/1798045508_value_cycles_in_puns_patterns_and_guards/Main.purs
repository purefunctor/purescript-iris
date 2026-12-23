module Main where

import Prelude

import Data.Tuple (Tuple(..))

operations :: { step :: Int -> Int }
operations = { step }

step :: Int -> Int
step = \n -> if n > 3 then n else operations.step (n + 1)

patternAlpha :: Int -> Int
patternAlpha =
  let
    Tuple first _ = Tuple patternBeta 1
  in
    first

patternBeta :: Int -> Int
patternBeta = \n -> if n > 3 then n else patternAlpha (n + 1)

guardAlpha :: Int -> Int
guardAlpha
  | const true guardBeta = \n -> n
  | otherwise = \n -> n + 1

guardBeta :: Int -> Int
guardBeta = \n -> guardAlpha n
