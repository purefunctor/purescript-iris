module Main where

import Prelude
import Iris.Effect (class Has, getService, type (&))
import Iris.Effect.Environment ((&))

newtype Clock = Clock Int
newtype Logger = Logger Int

type Services = Clock & Logger

readBoth :: Has Logger Services => forall @a. Has Clock Services => a -> Int
readBoth _ = case getService env, getService env of
  Logger logger, Clock clock -> logger - clock
  where
  env = Logger 31 & Clock 7

partial :: Int
partial = let readClock = readBoth @Boolean in readClock true

full :: Int
full = readBoth @Int 0
