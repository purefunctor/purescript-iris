module Main where

import First (First(..))
import Second (Second(..))
import Open

infixr 5 Pair as :+

single :: First
single = Single 1
