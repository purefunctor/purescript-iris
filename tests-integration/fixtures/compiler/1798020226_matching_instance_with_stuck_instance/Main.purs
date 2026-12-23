module Main where

import Class (k)
import First (A(..))
import Second (B(..))

inferred x = k A B x

checked :: forall x. x -> Int
checked x = k A B x
