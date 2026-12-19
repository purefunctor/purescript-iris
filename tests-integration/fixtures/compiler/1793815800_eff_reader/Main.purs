module Main (run) where

import Prelude

import Effect (Effect)
import Iris.Effect (class Has, type (&))
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect.Environment ((&))
import Iris.Effect.Environment as Environment

type Report = String -> Effect Unit

newtype Name = Name String

newtype Count = Count Int

greeting :: forall services error. Has Name services => Eff services error String
greeting = do
  Name name <- Eff.service @Name
  pure ("hello " <> name)

say :: forall services error. Report -> String -> Eff services error Unit
say report message = Eff.liftEffect (report message)

program :: forall services error. Has (Name & Count) services => Report -> Eff services error Unit
program report = do
  say report "start"
  outer <- greeting
  inner <- Eff.provide (Environment.singleton (Name "inner")) greeting
  local <- Eff.local @Name (\(Name name) -> Name (name <> "!")) greeting
  Count count <- Eff.service @Count
  combined <- (\left right -> left <> " & " <> right) <$> greeting <*> map show (pure count)
  say report (outer <> ", " <> inner <> ", " <> local <> ", " <> combined)

run :: Report -> Effect Unit
run report = do
  let
    action = void (Eff.launch { onUncaught: report } (Eff.provide (Name "outer" & Count 2) (program report)))
  report "built"
  action
  action
