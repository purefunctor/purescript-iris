module Main where

import Data.Show (class Show)

equation :: String -> String
equation (value :: Show Int => String) = value

lambda :: String -> String
lambda = \(value :: Show Int => String) -> value
