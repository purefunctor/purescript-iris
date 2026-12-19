module Main where

import Iris.Effect (class Has, Environment)

data A
data B
class Other a

rows :: forall r s. Has A r => Has B s => Environment r -> Environment s -> Int
--                  .
rows _ _ = 0

variable :: forall r a. Has a r => Has B r => Environment r -> a -> a
--                      .
variable _ x = x

between :: forall r. Has A r => Other A => Has B r => Environment r -> Int
--                   .
between _ = 0

scoped :: forall r. Has A r => forall a. Has B r => Environment r -> a -> a
--                  .
scoped _ x = x

annotated :: forall r. Has A r => {- keep -} Has B r => Environment r -> Int
--                     .
annotated _ = 0

-- diagnostics
