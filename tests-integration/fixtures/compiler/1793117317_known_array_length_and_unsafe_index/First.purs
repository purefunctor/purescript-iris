module First where

import Data.Array (head)
import Data.Maybe (Maybe(..))

firstOrEmpty :: Array String -> String
firstOrEmpty values = case head values of
  Nothing -> ""
  Just x -> x
