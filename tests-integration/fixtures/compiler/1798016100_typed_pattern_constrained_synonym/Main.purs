module Main where

import Data.Semigroup ((<>))
import Data.Show (class Show, show)

type Shower = forall a. Show a => a -> String

letPattern :: String
letPattern =
  let (function :: Shower) = show
  in function 1 <> function true

casePattern :: String
casePattern = case show of
  (function :: Shower) -> function 1 <> function true

guardPattern :: String
guardPattern
  | (function :: Shower) <- show = function 1 <> function true
