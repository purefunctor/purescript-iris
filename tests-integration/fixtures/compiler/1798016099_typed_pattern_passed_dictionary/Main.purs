module Main where

import Data.Semigroup ((<>))
import Data.Show (class Show, show)

equation :: (forall a. Show a => a -> String) -> String
equation (function :: forall a. Show a => a -> String) = function 1 <> function true

letPattern :: String
letPattern =
  let (function :: forall a. Show a => a -> String) = show
  in function 1 <> function true

casePattern :: String
casePattern = case show of
  (function :: forall a. Show a => a -> String) -> function 1 <> function true

guardPattern :: String
guardPattern
  | (function :: forall a. Show a => a -> String) <- show = function 1 <> function true
