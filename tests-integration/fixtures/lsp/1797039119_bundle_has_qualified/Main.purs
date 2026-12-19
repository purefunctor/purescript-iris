module Main where

import Iris.Effect as E

data A
data B
class Has :: Type -> Row Type -> Constraint
class Has a r

local :: forall r. Has A r => Has B r => Record r -> Int
--                 .
local _ = 1

run :: forall r. E.Has A r => E.Has B r => E.Environment r -> Int
--               .
run _ = 1

bundled :: forall r. E.Has (A E.& B) r => E.Environment r -> Int
bundled _ = 1

-- diagnostics
