module Main where

import Data.Semigroup ((<>))
import Data.Show (show)

identity :: forall a. a -> a
identity value = value

casePattern :: String
casePattern = case identity of
  function -> show (function 1) <> function "text"

guardPattern :: String
guardPattern
  | function <- show = function 1 <> function true
