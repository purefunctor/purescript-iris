module Main where

import Iris.Effect (class Has, Environment)

data Clock
data Logger

written :: forall r. Has Clock r => Has Logger r => Environment r -> Int
written _ = 0

inferred env = written env
