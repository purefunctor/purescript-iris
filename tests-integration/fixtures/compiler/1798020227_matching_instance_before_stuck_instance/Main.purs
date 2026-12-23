module Main where

import Class (k)
import First (A(..))
import Second (B(..))

checked :: forall x. x -> Int
checked x = k A B x
