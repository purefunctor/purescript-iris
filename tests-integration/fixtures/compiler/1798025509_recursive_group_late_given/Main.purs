module Main where

import Prelude

data Box a = Box a

class Describe a where
  describe :: a -> String

instance Describe (Box a) where
  describe _ = "instance"

render :: Describe (Box Int) => Int -> String
render count = if count == 0 then describe (Box (next count)) else "done"

next count = if count == 0 || render count == "done" then count else count + 1
