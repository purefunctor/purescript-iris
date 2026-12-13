module Main where

import Iris.Effect (class Has)

data Clock
data Logger

written :: forall r. Has Clock r => Has Logger r => Record r -> Int
written _ = 0

inferred env = written env
