module Main where

import Prelude
import Iris.Effect (class Has, getService)

newtype Clock = Clock Int
newtype Logger = Logger Int

type Services = (clock :: Clock, logger :: Logger)

readBoth :: Has Logger Services => forall @a. Has Clock Services => a -> Int
readBoth _ = case getService env, getService env of
  Logger logger, Clock clock -> logger - clock
  where
  env = { logger: Logger 31, clock: Clock 7 }

partial :: Int
partial = let readClock = readBoth @Boolean in readClock true

full :: Int
full = readBoth @Int 0
