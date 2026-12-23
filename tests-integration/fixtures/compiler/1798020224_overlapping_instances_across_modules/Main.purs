module Main where

import Class (c)
import First (A(..))
import Second (B(..))

test = c A B

annotated :: Int
annotated = c A B
