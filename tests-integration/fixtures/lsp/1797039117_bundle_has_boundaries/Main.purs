module Main where

import Iris.Effect (class Has)

data A
data B
class Other a

rows :: forall r s. Has A r => Has B s => Record r -> Record s -> Int
--                  .
rows _ _ = 0

variable :: forall r a. Has a r => Has B r => Record r -> a -> a
--                      .
variable _ x = x

between :: forall r. Has A r => Other A => Has B r => Record r -> Int
--                   .
between _ = 0

scoped :: forall r. Has A r => forall a. Has B r => Record r -> a -> a
--                  .
scoped _ x = x

annotated :: forall r. Has A r => {- keep -} Has B r => Record r -> Int
--                     .
annotated _ = 0

-- diagnostics
