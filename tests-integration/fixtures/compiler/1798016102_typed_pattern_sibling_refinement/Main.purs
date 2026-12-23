module Main where

import Data.Maybe (Maybe(..))
import Data.Show (show)

casePattern :: Int -> String
casePattern value = case Nothing, value of
  (first :: Maybe Int), 0 -> show first
  second, _ -> show second

equation :: (forall a. Maybe a) -> Int -> String
equation (first :: Maybe Int) 0 = show first
equation second _ = show second

wildcard :: Int -> String
wildcard value = case Nothing, value of
  (first :: Maybe Int), 0 -> show first
  (second :: Maybe _), _ -> show second
