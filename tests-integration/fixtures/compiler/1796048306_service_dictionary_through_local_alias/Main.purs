module Main where

import Prelude
import Iris.Effect (class Has, getService, type (&))
import Iris.Effect.Environment ((&))

newtype Clock = Clock Int
newtype Logger = Logger Int

type Services = Clock & Logger

readBoth :: Show Int => forall @a. Has Logger Services => Has Clock Services => a -> Int
readBoth _ = case getService env, getService env of
  Logger logger, Clock clock -> logger - clock
  where
  env = Logger 31 & Clock 7

aliased :: Int
aliased = let h = readBoth in h true
