module Main where

import Prelude

import Control.Monad.Writer.Class (listen, tell)
import Data.Tuple (Tuple(..))
import Uncurried.Writer (Writer, runWriter)

receipt :: String -> String -> { items :: String, text :: String }
receipt first second = case runWriter print of
  Tuple items text -> { items, text }
  where
  print :: Writer String String
  print = do
    tell "Items:\n"
    Tuple _ items <- listen do
      tell (first <> "\n")
      tell (second <> "\n")
    tell "Paid\n"
    pure items
