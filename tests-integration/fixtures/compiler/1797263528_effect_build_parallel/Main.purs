module Main (concurrent, serial) where

import Prelude

import Control.Parallel.Class (parallel, sequential)
import Iris.Effect.Build as Build
import Iris.Effect.Eff (Eff)

type Action = Eff () String Unit

concurrent :: Action -> Action -> Action -> Action
concurrent left right = Build.run (sequential ado
  _ <- parallel (Build.lift left)
  _ <- parallel (Build.lift right)
  in {})

serial :: Action -> Action -> Action -> Action
serial left right = Build.run (ado
  _ <- Build.lift left
  _ <- Build.lift right
  in {})
