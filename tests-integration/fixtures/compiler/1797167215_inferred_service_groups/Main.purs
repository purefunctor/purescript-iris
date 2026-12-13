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

run = Eff.run { clock: Clock 7, logger: Logger 31 } combined

separate = { first: Eff.service @Clock, second: Eff.service @Time }
