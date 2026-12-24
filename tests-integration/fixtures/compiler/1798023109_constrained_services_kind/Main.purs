module Main where

import Prelude

import Iris.Effect (Environment, Services)

foreign import data Constrained :: Show Int => Services

environment :: Environment Constrained -> Int
environment _ = 1
