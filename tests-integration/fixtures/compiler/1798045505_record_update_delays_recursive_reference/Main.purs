module Main where

import Prelude

type Operations = { step :: Int -> Int, limit :: Int }

defaults :: Operations
defaults = { step: \n -> n, limit: 3 }

operations :: Operations
operations = defaults { step = step }

step :: Int -> Int
step = \n -> if n > operations.limit then n else operations.step (n + 1)
