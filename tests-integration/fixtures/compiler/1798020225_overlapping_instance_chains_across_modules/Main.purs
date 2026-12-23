module Main where

import Class (k)
import First (A(..))
import Second (B(..))

onlyFirst :: Int
onlyFirst = k A 1

onlyFirstElse :: Int
onlyFirstElse = k A ""

onlySecond :: Int
onlySecond = k 1 B

both :: Int
both = k A B
