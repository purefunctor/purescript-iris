module Constraint where

import Library (class C)

g :: forall a. C a => a -> Int
g _ = 1

f = g 1
