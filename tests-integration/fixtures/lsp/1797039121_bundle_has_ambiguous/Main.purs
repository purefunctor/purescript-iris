module Main where

import Iris.Effect (class Has)
import Other (class Has)

data A
data B

run :: forall r. Has A r => Has B r => Record r -> Int
--               .
run _ = 0

-- diagnostics
