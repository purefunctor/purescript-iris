module Main where

import Iris.Effect (class Has, type (&))

data A
data B
type Id a = a

alias :: forall r a. Has (Id a) r => Has B r => Record r -> a -> a
--                   .
alias _ x = x

repeated :: forall r. Has A r => Has (A) r => Record r -> Int
--                    .
repeated _ = 0

overlap :: forall r. Has (A & B) r => Has B r => Record r -> Int
--                   .
overlap _ = 0

-- diagnostics
