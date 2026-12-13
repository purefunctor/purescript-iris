module Main where

import Iris.Effect (class Has)

data Clock
type Time = Clock
data Logger
data Metrics

logger :: forall r. Has Logger (clock :: Clock | r) => Record r -> Int
logger _ = 1

metrics :: forall r. Has Metrics (clock :: Time | r) => Record r -> Int
metrics _ = 2

shared env = { log: logger env, count: metrics env }

separate left right = { log: logger left, count: metrics right }
