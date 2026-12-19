module Main where

import Iris.Effect (class Has, Environment)

data Logger a
data Clock
data Store

run :: forall r a. Has Clock r => Has (Logger a) r => Has Store r => Environment r -> a -> a
--                                 .
run _ value = value

-- diagnostics
