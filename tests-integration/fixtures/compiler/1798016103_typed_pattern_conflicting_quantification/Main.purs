module Main where

import Data.Show (show)

identity :: forall a. a -> a
identity value = value

casePattern :: Int -> String
casePattern value = case identity, value of
  (function :: Int -> Int), 0 -> show (function 1)
  (function :: forall a. a -> a), _ -> function "text"

equation :: (forall a. a -> a) -> Int -> String
equation (function :: Int -> Int) 0 = show (function 1)
equation (function :: forall a. a -> a) _ = function "text"
