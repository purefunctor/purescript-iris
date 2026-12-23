module Main where

import Class (class K, k)
import First (A(..))
import Second (B(..))

givenExact :: K A B Int => Int
givenExact = k A B 0
