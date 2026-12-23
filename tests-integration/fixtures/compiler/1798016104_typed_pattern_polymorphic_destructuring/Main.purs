module Main where

import Data.Maybe (Maybe(..))

casePattern :: Int
casePattern = case Nothing of
  (Just _ :: forall a. Maybe a) -> 1
  _ -> 2

equation :: (forall a. Maybe a) -> Int
equation (Just _ :: forall a. Maybe a) = 1
equation _ = 2

mixed :: Int
mixed = case Nothing of
  (Just _ :: forall a. Maybe a) -> 1
  Just _ -> 2
  Nothing -> 3
