module Main where

import Iris.Effect (class Has, Environment, type (&))

data Clock
type Time = Clock
data Logger
data Metrics

logger :: forall r. Has Logger (Clock & r) => Environment r -> Int
logger _ = 1

metrics :: forall r. Has Metrics (Time & r) => Environment r -> Int
metrics _ = 2

shared env = { log: logger env, count: metrics env }

separate left right = { log: logger left, count: metrics right }
