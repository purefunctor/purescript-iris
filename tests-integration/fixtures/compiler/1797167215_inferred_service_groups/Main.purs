module Main where

import Prelude
import Iris.Effect.Eff as Eff

newtype Clock = Clock Int
type Time = Clock
newtype Logger = Logger Int

combined = do
  Clock first <- Eff.service @Clock
  Logger offset <- Eff.service @Logger
  Clock second <- Eff.service @Time
  pure (first + offset + second)

separate = { first: Eff.service @Clock, second: Eff.service @Time }
