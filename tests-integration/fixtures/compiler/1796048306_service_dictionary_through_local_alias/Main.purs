module Main where

import Prelude
import Iris.Effect (class Has, getService)

newtype Clock = Clock Int
newtype Logger = Logger Int

type Services = (clock :: Clock, logger :: Logger)

readBoth :: Show Int => forall @a. Has Logger Services => Has Clock Services => a -> Int
readBoth _ = case getService env, getService env of
  Logger logger, Clock clock -> logger - clock
  where
  env = { logger: Logger 31, clock: Clock 7 }

aliased :: Int
aliased = let h = readBoth in h true
