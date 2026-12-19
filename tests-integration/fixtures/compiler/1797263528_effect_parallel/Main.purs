module Main (concurrent, serial) where

import Prelude

import Control.Parallel.Class (parallel, sequential)
import Iris.Effect.Eff (Eff)
import Iris.Effect (None)

type Action = Eff None String Unit

concurrent :: Action -> Action -> Action -> Action
concurrent left right use = do
  sequential ado
    _ <- parallel left
    _ <- parallel right
    in unit
  use

serial :: Action -> Action -> Action -> Action
serial left right use = do
  ado
    _ <- left
    _ <- right
    in unit
  use
