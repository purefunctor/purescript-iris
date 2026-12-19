module Main where

import Prelude
import Iris.Effect.Eff as Eff
import Iris.Effect.Environment ((&))

newtype Clock = Clock Int
type Time = Clock
newtype Logger = Logger Int

combined = do
  Clock first <- Eff.service @Clock
  Logger offset <- Eff.service @Logger
  Clock second <- Eff.service @Time
  pure (first + offset + second)

run = Eff.run (Eff.provide (Clock 7 & Logger 31) combined)

separate = { first: Eff.service @Clock, second: Eff.service @Time }
