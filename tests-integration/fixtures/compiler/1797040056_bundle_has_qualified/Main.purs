module Main where

import Iris.Effect as E

data A
data B
data C

class Has :: Type -> Row Type -> Constraint
class Has a r

local :: forall r. Has A r => Has B r => Record r -> Int
local _ = 1

run :: forall r. E.Has (A E.& B) r => E.Has C r => E.Environment r -> Int
run _ = 1

bundled :: forall r. E.Has ((A E.& B) E.& C) r => E.Environment r -> Int
bundled _ = 1
