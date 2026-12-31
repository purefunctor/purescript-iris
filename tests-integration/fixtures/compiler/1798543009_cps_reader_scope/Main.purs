module Main where

import Prelude

import Control.Monad.Reader.Class (ask, local)
import Uncurried.Reader (Reader, runReader)

link :: String -> Reader String String
link path = do
  root <- ask
  pure (root <> path)

links :: String -> { invoice :: String, home :: String }
links root = runReader root do
  invoice <- local (_ <> "/billing") (link "/invoice")
  home <- link "/home"
  pure { invoice, home }
