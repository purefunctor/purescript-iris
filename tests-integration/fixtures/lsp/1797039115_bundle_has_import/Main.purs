module Main where

import Iris.Effect (class Has)

data Logger a
data Clock
data Store

run :: forall r a. Has Clock r => Has (Logger a) r => Has Store r => Record r -> a -> a
--                                 .
run _ value = value

-- diagnostics
