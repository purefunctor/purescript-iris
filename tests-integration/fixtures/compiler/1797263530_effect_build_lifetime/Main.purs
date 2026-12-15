module Main (program) where

import Prelude

import Iris.Effect.Build as Build
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff

type Action = Eff () String Unit

program :: Action -> Action -> Action -> Action -> Action -> Action -> Action
program open close disconnect startup child use =
  let
    services = do
      _ <- Build.resource open (\_ -> close)
      _ <- Build.resource (pure unit) (\_ -> disconnect)
      Build.lift startup
      pure {}
  in
    Build.run services do
      _ <- Eff.fork (Eff.fork child)
      use
