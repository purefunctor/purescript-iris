module Main where

import Iris.Effect (class Has, Environment, type (&))

data A
data B
type Id a = a

alias :: forall r a. Has (Id a) r => Has B r => Environment r -> a -> a
--                   .
alias _ x = x

repeated :: forall r. Has A r => Has (A) r => Environment r -> Int
--                    .
repeated _ = 0

overlap :: forall r. Has (A & B) r => Has B r => Environment r -> Int
--                   .
overlap _ = 0

-- diagnostics
