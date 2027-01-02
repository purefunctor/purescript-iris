module Data.Array where

import Data.Maybe (Maybe(..))

head :: Array Int -> Maybe Int
head xs = case xs of
  [ _, y ] -> Just y
  _ -> Nothing
