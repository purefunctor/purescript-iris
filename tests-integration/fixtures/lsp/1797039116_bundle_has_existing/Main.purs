module Main where

import Iris.Effect (class Has, Environment, type (&))

data A
data B
data C

run :: forall r. Has (A & B) r => Has C r => Environment r -> Int
--                                    .
run _ = 1

-- diagnostics
