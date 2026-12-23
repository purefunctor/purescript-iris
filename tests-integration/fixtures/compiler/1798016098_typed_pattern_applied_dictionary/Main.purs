module Main where

import Data.Show (show)

letPattern :: String
letPattern =
  let (function :: Int -> String) = show
  in function 1

casePattern :: String
casePattern = case show of
  (function :: Int -> String) -> function 1

guardPattern :: String
guardPattern
  | (function :: Int -> String) <- show = function 1

laterBranch :: Int -> String
laterBranch value = case show, value of
  _, 0 -> "zero"
  (function :: Int -> String), _ -> function 1

namedPattern :: String
namedPattern = case show of
  named@(function :: Int -> String) -> function 1
