module Main where

import Iris.Effect (class Has)

data A
data B
data Pair a b
infixr 4 type Pair as &

run :: forall r. Has A r => Has B r => Record r -> Int
--               .
run _ = 0

-- diagnostics
